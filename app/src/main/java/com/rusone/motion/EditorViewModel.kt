package com.rusone.motion

import android.app.Application
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.rusone.motion.engine.KeyframeInfo
import com.rusone.motion.engine.Mp4Exporter
import com.rusone.motion.engine.ProjectStore
import com.rusone.motion.engine.RustEngine
import com.rusone.motion.engine.SceneSummary
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream

data class EditorUiState(
    val projectFile: File? = null,
    val xml: String = "",
    val summary: SceneSummary? = null,
    val selectedId: Long? = null,
    val timeMs: Float = 0f,
    val framePng: ByteArray? = null,
    val report: String = "",
    val message: String? = null,
    val error: String? = null,
    val dirty: Boolean = false,
    val undoDepth: Int = 0,
    val redoDepth: Int = 0,
    val playing: Boolean = false,
    val busy: Boolean = false,
    val multiSelect: Boolean = false,
    val selectedIds: Set<Long> = emptySet(),
    val layerThumbs: Map<Long, ByteArray> = emptyMap(),
)

/**
 * Editor state holder. Every scene change goes through the Rust engine
 * (`RustEngine.applyEdits`), so the UI never edits XML by hand.
 */
class EditorViewModel(app: Application) : AndroidViewModel(app) {

    val store = ProjectStore(File(app.filesDir, "projects"))

    private val _state = MutableStateFlow(EditorUiState())
    val state: StateFlow<EditorUiState> = _state.asStateFlow()

    private val undoStack = ArrayDeque<String>()
    private val redoStack = ArrayDeque<String>()
    private var renderJob: Job? = null
    private var playJob: Job? = null

    // ---------------------------------------------------------------- lifecycle

    fun newProject(title: String, width: Int, height: Int, durationMs: Float, fps: Float) {
        try {
            val xml = RustEngine.newProject(title.ifBlank { "New Project" }, width, height, durationMs, fps)
            undoStack.clear()
            redoStack.clear()
            _state.value = EditorUiState(xml = xml, error = null)
            refresh()
        } catch (e: RuntimeException) {
            _state.value = _state.value.copy(error = e.message ?: "cannot create project")
        }
    }

    fun openProject(file: File) {
        try {
            val xml = store.load(file)
            RustEngine.normalize(xml) // validates, throws with a real message on bad files
            undoStack.clear()
            redoStack.clear()
            _state.value = EditorUiState(projectFile = file, xml = xml, error = null)
            refresh()
        } catch (e: RuntimeException) {
            _state.value = _state.value.copy(error = e.message ?: "cannot open ${file.name}")
        }
    }

    fun save() {
        val s = _state.value
        if (s.xml.isBlank()) return
        val name = s.summary?.title?.ifBlank { null } ?: s.projectFile?.nameWithoutExtension ?: "Project"
        try {
            val file = store.save(name, s.xml)
            _state.value = s.copy(projectFile = file, dirty = false, message = "Saved to ${file.name}", error = null)
        } catch (e: Exception) {
            _state.value = s.copy(error = "save failed: ${e.message}")
        }
    }

    fun exportPng(dir: File): File? {
        val s = _state.value
        val summary = s.summary ?: return null
        return try {
            val assets = loadAssets(s.xml)
            val bytes = if (assets.isEmpty()) RustEngine.renderPng(s.xml, s.timeMs, summary.exportWidth, summary.exportHeight)
            else RustEngine.renderPngWithAssets(s.xml, s.timeMs, summary.exportWidth, summary.exportHeight, assets)
            if (!dir.exists()) dir.mkdirs()
            val name = (summary.title.ifBlank { "export" }) + "_" + s.timeMs.toInt() + "ms.png"
            val out = File(dir, name.replace(Regex("[^A-Za-z0-9_.-]"), "_"))
            out.writeBytes(bytes)
            _state.value = s.copy(message = "Exported ${out.name} (${bytes.size} bytes)", error = null)
            out
        } catch (e: RuntimeException) {
            _state.value = s.copy(error = "export failed: ${e.message}")
            null
        }
    }

    fun exportGif(dir: File, fps: Float): File? {
        val s = _state.value
        val summary = s.summary ?: return null
        return try {
            val assets = loadAssets(s.xml)
            val bytes = if (assets.isEmpty()) RustEngine.renderGif(s.xml, fps, summary.exportWidth, summary.exportHeight)
            else RustEngine.renderGifWithAssets(s.xml, fps, summary.exportWidth, summary.exportHeight, assets)
            if (!dir.exists()) dir.mkdirs()
            val name = (summary.title.ifBlank { "export" }) + ".gif"
            val out = File(dir, name.replace(Regex("[^A-Za-z0-9_.-]"), "_"))
            out.writeBytes(bytes)
            _state.value = s.copy(message = "Exported ${out.name} (${bytes.size} bytes, $fps fps)", error = null)
            out
        } catch (e: RuntimeException) {
            _state.value = s.copy(error = "gif export failed: ${e.message}")
            null
        }
    }

    /** Encode the whole timeline to an H.264 MP4 on a background thread (MediaCodec + MediaMuxer). */
    fun exportMp4(dir: File, fps: Float) {
        val s = _state.value
        val summary = s.summary ?: return
        if (s.busy) return
        val xml = s.xml
        viewModelScope.launch {
            _state.value = _state.value.copy(busy = true, message = "Exporting MP4…", error = null)
            try {
                val file = withContext(Dispatchers.IO) {
                    val w = summary.exportWidth
                    val h = summary.exportHeight
                    val safeFps = if (fps > 0f) fps else 30f
                    val count = kotlin.math.ceil(summary.totalTime / 1000.0 * safeFps).toInt().coerceAtLeast(1)
                    val bitrate = (w.toDouble() * h * safeFps * 0.15).toInt().coerceIn(1_000_000, 40_000_000)
                    if (!dir.exists()) dir.mkdirs()
                    val name = (summary.title.ifBlank { "export" } + ".mp4").replace(Regex("[^A-Za-z0-9_.-]"), "_")
                    val out = File(dir, name)
                    val assets = loadAssets(xml)
                    Mp4Exporter.encode(out, w, h, safeFps, count, bitrate, { i ->
                        if (assets.isEmpty()) RustEngine.renderFrame(xml, i * 1000f / safeFps, w, h)
                        else RustEngine.renderFrameWithAssets(xml, i * 1000f / safeFps, w, h, assets)
                    })
                    out
                }
                _state.value = _state.value.copy(busy = false, message = "Exported ${file.name} (${file.length()} bytes, $fps fps)", error = null)
            } catch (e: Exception) {
                _state.value = _state.value.copy(busy = false, error = "mp4 export failed: ${e.message}")
            }
        }
    }

    /** Write the current scene XML (the same format the editor saves) to [dir]. */
    fun exportXml(dir: File): File? {
        val s = _state.value
        val summary = s.summary ?: return null
        return try {
            if (!dir.exists()) dir.mkdirs()
            val name = (summary.title.ifBlank { "export" } + ".xml").replace(Regex("[^A-Za-z0-9_.-]"), "_")
            val out = File(dir, name)
            out.writeText(s.xml, Charsets.UTF_8)
            _state.value = s.copy(message = "Exported ${out.name} (${out.length()} bytes)", error = null)
            out
        } catch (e: Exception) {
            _state.value = s.copy(error = "xml export failed: ${e.message}")
            null
        }
    }


    /** Bundle the scene XML and every referenced media file into a zip project package. */
    fun exportProjectPackage(dir: File): File? {
        val s = _state.value
        val summary = s.summary ?: return null
        return try {
            if (!dir.exists()) dir.mkdirs()
            val base = summary.title.ifBlank { "export" }.replace(Regex("[^A-Za-z0-9_.-]"), "_")
            val out = File(dir, "${base}_package.zip")
            var mediaCount = 0
            ZipOutputStream(out.outputStream().buffered()).use { zip ->
                zip.putNextEntry(ZipEntry("project.xml"))
                zip.write(s.xml.toByteArray(Charsets.UTF_8))
                zip.closeEntry()
                val refs = LinkedHashSet<String>()
                Regex("<fillImage[^>]*value=\"([^\"]+)\"").findAll(s.xml).forEach { refs.add(it.groupValues[1]) }
                Regex("<audio[^>]*src=\"([^\"]+)\"").findAll(s.xml).forEach { refs.add(it.groupValues[1]) }
                for (ref in refs) {
                    val f = resolveMedia(ref) ?: continue
                    if (!f.isFile) continue
                    zip.putNextEntry(ZipEntry("media/" + f.name))
                    f.inputStream().use { it.copyTo(zip) }
                    zip.closeEntry()
                    mediaCount++
                }
            }
            _state.value = s.copy(message = "Exported ${out.name} (project.xml + $mediaCount media, ${out.length()} bytes)", error = null)
            out
        } catch (e: Exception) {
            _state.value = s.copy(error = "project package export failed: ${e.message}")
            null
        }
    }

    /** Render every frame at [fps] to a numbered PNG or JPEG file (background thread). */
    fun exportSequence(dir: File, fps: Float, jpeg: Boolean, quality: Int = 90) {
        val s = _state.value
        val summary = s.summary ?: return
        if (s.busy) return
        val xml = s.xml
        viewModelScope.launch {
            _state.value = _state.value.copy(busy = true, message = "Exporting Image Sequence…", error = null)
            try {
                val written = withContext(Dispatchers.IO) {
                    val w = summary.exportWidth
                    val h = summary.exportHeight
                    val safeFps = if (fps > 0f) fps else 30f
                    val count = kotlin.math.ceil(summary.totalTime / 1000.0 * safeFps).toInt().coerceAtLeast(1)
                    if (!dir.exists()) dir.mkdirs()
                    val base = summary.title.ifBlank { "export" }.replace(Regex("[^A-Za-z0-9_.-]"), "_")
                    val ext = if (jpeg) "jpg" else "png"
                    val assets = loadAssets(xml)
                    for (i in 0 until count) {
                        val t = i * 1000f / safeFps
                        val bytes = if (jpeg) {
                            val rgba = if (assets.isEmpty()) RustEngine.renderFrame(xml, t, w, h)
                            else RustEngine.renderFrameWithAssets(xml, t, w, h, assets)
                            rgbaToJpeg(rgba, w, h, quality)
                        } else {
                            if (assets.isEmpty()) RustEngine.renderPng(xml, t, w, h)
                            else RustEngine.renderPngWithAssets(xml, t, w, h, assets)
                        }
                        File(dir, "${base}_${String.format("%04d", i)}.$ext").writeBytes(bytes)
                    }
                    count
                }
                _state.value = _state.value.copy(busy = false, message = "Exported $written ${if (jpeg) "JPEG" else "PNG"} frames", error = null)
            } catch (e: Exception) {
                _state.value = _state.value.copy(busy = false, error = "image sequence export failed: ${e.message}")
            }
        }
    }

    /** Android Bitmap JPEG encoder (MediaCodec is not used for still images). */
    private fun rgbaToJpeg(rgba: ByteArray, w: Int, h: Int, quality: Int): ByteArray {
        val pixels = IntArray(w * h)
        for (i in pixels.indices) {
            val r = rgba[i * 4].toInt() and 0xFF
            val g = rgba[i * 4 + 1].toInt() and 0xFF
            val b = rgba[i * 4 + 2].toInt() and 0xFF
            val a = rgba[i * 4 + 3].toInt() and 0xFF
            // JPEG has no alpha: composite on opaque black like the reference background.
            pixels[i] = (0xFF shl 24) or (r shl 16) or (g shl 8) or b
        }
        val bmp = Bitmap.createBitmap(pixels, w, h, Bitmap.Config.ARGB_8888)
        val out = java.io.ByteArrayOutputStream()
        bmp.compress(Bitmap.CompressFormat.JPEG, quality.coerceIn(1, 100), out)
        bmp.recycle()
        return out.toByteArray()
    }

    fun clearMessage() {
        _state.value = _state.value.copy(message = null, error = null)
    }

    // ---------------------------------------------------------------- selection & time

    fun select(id: Long?) {
        _state.value = _state.value.copy(selectedId = id)
        refresh(render = false)
    }

    fun setTime(ms: Float) {
        val s = _state.value
        val total = s.summary?.totalTime ?: return
        val clamped = ms.coerceIn(0f, total)
        _state.value = s.copy(timeMs = clamped)
        refresh(render = true)
    }

    fun togglePlay() {
        val s = _state.value
        if (s.playing) {
            playJob?.cancel()
            playJob = null
            _state.value = s.copy(playing = false)
            return
        }
        val total = s.summary?.totalTime ?: return
        _state.value = s.copy(playing = true)
        playJob = viewModelScope.launch {
            var t = _state.value.timeMs
            while (isActive) {
                delay(50)
                t += 50f
                if (t >= total) t = 0f
                _state.value = _state.value.copy(timeMs = t)
                renderPreview()
            }
            _state.value = _state.value.copy(playing = false)
        }
    }

    // ---------------------------------------------------------------- edits

    private fun mutate(op: JSONObject) {
        val s = _state.value
        if (s.xml.isBlank()) return
        try {
            val newXml = RustEngine.applyEdits(s.xml, op.toString())
            undoStack.addLast(s.xml)
            while (undoStack.size > 40) undoStack.removeFirst()
            redoStack.clear()
            _state.value = s.copy(
                xml = newXml,
                dirty = true,
                error = null,
                message = null,
                undoDepth = undoStack.size,
                redoDepth = 0,
            )
            refresh()
        } catch (e: RuntimeException) {
            _state.value = s.copy(error = e.message ?: "edit failed")
        }
    }

    fun addShape(template: String) = mutate(JSONObject().put("op", "addShape").put("template", template))

    fun addText(content: String) = mutate(JSONObject().put("op", "addText").put("content", content))

    fun addNull() = mutate(JSONObject().put("op", "addNull"))

    fun addImage(src: String, label: String? = null) {
        val op = JSONObject().put("op", "addImage").put("src", src)
        if (!label.isNullOrBlank()) op.put("label", label)
        mutate(op)
    }

    fun addAudio(src: String, label: String? = null) {
        val op = JSONObject().put("op", "addAudio").put("src", src)
        if (!label.isNullOrBlank()) op.put("label", label)
        mutate(op)
    }

    /** Fill tab: use an imported image as the layer fill (fillType media). */
    fun setFillMedia(src: String) {
        val id = _state.value.selectedId ?: return
        mutate(JSONObject().put("op", "setFillMedia").put("id", id).put("src", src))
    }

    /** Templates tab: add a built-in animated template (title / lower_third / color_pop). */
    fun applyTemplate(name: String) = mutate(JSONObject().put("op", "applyTemplate").put("name", name))

    /** Copy a picked content uri into app storage and add it as an image or audio layer. */
    fun importMedia(uri: Uri, kind: String) {
        viewModelScope.launch {
            try {
                val app = getApplication<Application>()
                val dir = File(app.filesDir, "media").apply { mkdirs() }
                val mime = app.contentResolver.getType(uri) ?: ""
                val ext = when {
                    mime.contains("png") -> "png"
                    mime.contains("jpeg") || mime.contains("jpg") -> "jpg"
                    mime.contains("gif") -> "gif"
                    mime.contains("webp") -> "webp"
                    mime.contains("wav") -> "wav"
                    mime.contains("mpeg") || mime.contains("mp3") -> "mp3"
                    mime.contains("mp4") || mime.contains("m4a") -> "m4a"
                    mime.contains("ogg") -> "ogg"
                    else -> if (kind == "audio") "mp3" else "png"
                }
                val out = File(dir, "media_${System.currentTimeMillis()}.$ext")
                val ok = withContext(Dispatchers.IO) {
                    val input = app.contentResolver.openInputStream(uri) ?: return@withContext false
                    input.use { i -> out.outputStream().use { o -> i.copyTo(o) } }
                    true
                }
                if (!ok) throw RuntimeException("cannot open the picked file")
                val rel = "media/${out.name}"
                if (kind == "audio") addAudio(rel, out.nameWithoutExtension) else addImage(rel, out.nameWithoutExtension)
            } catch (e: Exception) {
                _state.value = _state.value.copy(error = "import failed: ${e.message}")
            }
        }
    }

    // ---------------------------------------------------------------- multi-select (select bar)

    fun enterMultiSelect(id: Long) {
        val s = _state.value
        _state.value = s.copy(multiSelect = true, selectedIds = setOf(id))
    }

    fun toggleMultiSelect(id: Long) {
        val s = _state.value
        val next = if (s.selectedIds.contains(id)) s.selectedIds - id else s.selectedIds + id
        _state.value = s.copy(selectedIds = next, multiSelect = next.isNotEmpty())
    }

    fun selectAllLayers() {
        val s = _state.value
        val ids = s.summary?.layers?.map { it.id }?.toSet() ?: emptySet()
        _state.value = s.copy(multiSelect = ids.isNotEmpty(), selectedIds = ids)
    }

    fun clearMultiSelect() {
        _state.value = _state.value.copy(multiSelect = false, selectedIds = emptySet())
    }

    private fun commitBatch(newXml: String, selectedId: Long?, message: String) {
        val s = _state.value
        undoStack.addLast(s.xml)
        while (undoStack.size > 40) undoStack.removeFirst()
        redoStack.clear()
        _state.value = s.copy(
            xml = newXml, selectedId = selectedId, multiSelect = false, selectedIds = emptySet(),
            dirty = true, error = null, message = message,
            undoDepth = undoStack.size, redoDepth = 0,
        )
        refresh()
    }

    /** Select bar: group the selected layers into a new Null "Group N" layer. */
    fun groupSelected() {
        val s = _state.value
        val ids = s.selectedIds
        if (ids.isEmpty()) return
        val arr = JSONArray()
        ids.forEach { arr.put(it) }
        try {
            val newXml = RustEngine.applyEdits(s.xml, JSONObject().put("op", "group").put("ids", arr).toString())
            commitBatch(newXml, ids.lastOrNull(), "Grouped ${ids.size} layers")
        } catch (e: RuntimeException) {
            _state.value = s.copy(error = e.message ?: "group failed")
        }
    }

    /** Select bar: delete every layer in the multi-selection. */
    fun deleteMultiSelected() {
        val s = _state.value
        val ids = s.selectedIds
        if (ids.isEmpty()) return
        try {
            var xml = s.xml
            for (id in ids) {
                xml = RustEngine.applyEdits(xml, JSONObject().put("op", "delete").put("id", id).toString())
            }
            commitBatch(xml, null, "Deleted ${ids.size} layers")
        } catch (e: RuntimeException) {
            _state.value = s.copy(error = e.message ?: "delete failed")
        }
    }

    /** Select bar: duplicate every layer in the multi-selection. */
    fun duplicateMultiSelected() {
        val s = _state.value
        val ids = s.selectedIds
        if (ids.isEmpty()) return
        try {
            var xml = s.xml
            for (id in ids) {
                xml = RustEngine.applyEdits(xml, JSONObject().put("op", "duplicate").put("id", id).toString())
            }
            commitBatch(xml, null, "Duplicated ${ids.size} layers")
        } catch (e: RuntimeException) {
            _state.value = s.copy(error = e.message ?: "duplicate failed")
        }
    }

    /** Duplicate the single selected layer (keeps parent, fill, effects and keyframes). */
    fun duplicateSelected() {
        val id = _state.value.selectedId ?: return
        mutate(JSONObject().put("op", "duplicate").put("id", id))
    }

    fun deleteSelected() {
        val id = _state.value.selectedId ?: return
        val s = _state.value
        try {
            val newXml = RustEngine.applyEdits(s.xml, JSONObject().put("op", "delete").put("id", id).toString())
            undoStack.addLast(s.xml)
            if (undoStack.size > 40) undoStack.removeFirst()
            redoStack.clear()
            _state.value = s.copy(xml = newXml, selectedId = null, dirty = true, error = null, undoDepth = undoStack.size, redoDepth = 0)
            refresh()
        } catch (e: RuntimeException) {
            _state.value = s.copy(error = e.message ?: "delete failed")
        }
    }

    fun setTransform(prop: String, value: String) {
        val id = _state.value.selectedId ?: return
        mutate(JSONObject().put("op", "setTransform").put("id", id).put("prop", prop).put("value", value))
    }

    fun setLocation(x: Float, y: Float) {
        val id = _state.value.selectedId ?: return
        val z = _state.value.summary?.layers?.find { it.id == id }?.location?.getOrNull(2) ?: 0f
        setTransform("location", "$x,$y,$z")
    }

    fun setOpacity(v: Float) = setTransform("opacity", v.toString())

    fun setScale(s: Float) {
        val id = _state.value.selectedId ?: return
        val sy = _state.value.summary?.layers?.find { it.id == id }?.scale?.getOrNull(1) ?: s
        setTransform("scale", "$s,$sy")
    }

    fun setRotation(deg: Float) = setTransform("rotation", deg.toString())

    fun setBlending(mode: String) {
        val id = _state.value.selectedId ?: return
        mutate(JSONObject().put("op", "setBlending").put("id", id).put("mode", mode))
    }

    fun renameSelected(label: String) {
        val id = _state.value.selectedId ?: return
        if (label.isBlank()) return
        mutate(JSONObject().put("op", "rename").put("id", id).put("label", label))
    }

    fun setTiming(startMs: Float, endMs: Float) {
        val id = _state.value.selectedId ?: return
        mutate(JSONObject().put("op", "setTiming").put("id", id).put("startTime", startMs).put("endTime", endMs))
    }

    fun reorderSelected(delta: Int) {
        val s = _state.value
        val id = s.selectedId ?: return
        val layers = s.summary?.layers ?: return
        val index = layers.indexOfFirst { it.id == id }
        if (index < 0) return
        val to = (index + delta).coerceIn(0, layers.size - 1)
        if (to == index) return
        mutate(JSONObject().put("op", "reorder").put("id", id).put("toIndex", to))
    }

    /** Normalised keyframe time of the playhead inside the selected layer's window. */
    fun keyframeTime(): Float? {
        val s = _state.value
        val layer = s.summary?.layers?.find { it.id == s.selectedId } ?: return null
        val span = layer.endTime - layer.startTime
        if (span <= 0f) return null
        return ((s.timeMs - layer.startTime) / span).coerceIn(0f, 1f)
    }

    fun addKeyframe(kind: String, param: String, value: String, easing: String = "cubicBezier 0.42 0.0 0.58 1.0", effectId: String? = null) {
        val id = _state.value.selectedId ?: return
        val t = keyframeTime() ?: return
        val target = JSONObject().put("kind", kind).put("param", param)
        if (effectId != null) target.put("effect", effectId)
        mutate(
            JSONObject().put("op", "keyframe").put("id", id).put("target", target)
                .put("t", t.toDouble()).put("value", value).put("easing", easing)
        )
    }

    fun removeKeyframeAtPlayhead() {
        val s = _state.value
        val id = s.selectedId ?: return
        val layer = s.summary?.layers?.find { it.id == id } ?: return
        val t = keyframeTime() ?: return
        val ops = JSONArray()
        for (prop in listOf("location", "scale", "rotation", "opacity")) {
            ops.put(
                JSONObject().put("op", "keyframeRemove").put("id", id)
                    .put("target", JSONObject().put("kind", "transform").put("param", prop))
                    .put("t", t.toDouble())
            )
        }
        val before = _state.value.xml
        try {
            val newXml = RustEngine.applyEdits(before, ops.toString())
            _state.value = s.copy(xml = newXml, dirty = true, error = null)
            refresh()
        } catch (e: RuntimeException) {
            _state.value = s.copy(error = e.message ?: "no keyframe at playhead")
        }
    }

    /** Keyframes of one track of the selected layer (graph editor data). */
    fun trackKeyframes(param: String, kind: String = "transform", effectId: String? = null): List<KeyframeInfo> {
        val s = _state.value
        val id = s.selectedId ?: return emptyList()
        if (s.xml.isBlank()) return emptyList()
        return try {
            RustEngine.track(s.xml, id, kind, param, effectId)
        } catch (e: RuntimeException) {
            emptyList()
        }
    }

    /** Graph editor: replace the easing curve of the keyframe at time [t]. */
    fun setKeyframeEasing(t: Float, param: String, easing: String, kind: String = "transform", effectId: String? = null) {
        val id = _state.value.selectedId ?: return
        val target = JSONObject().put("kind", kind).put("param", param)
        if (effectId != null) target.put("effect", effectId)
        mutate(
            JSONObject().put("op", "setKeyframeEasing").put("id", id).put("target", target)
                .put("t", t.toDouble()).put("easing", easing)
        )
    }

    fun setClippingMask(enabled: Boolean) {
        val id = _state.value.selectedId ?: return
        mutate(JSONObject().put("op", "setClippingMask").put("id", id).put("enabled", enabled))
    }

    fun setSpeed(speed: Float) {
        val id = _state.value.selectedId ?: return
        mutate(JSONObject().put("op", "setSpeed").put("id", id).put("speed", speed.toDouble()))
    }

    /** Step one frame forward (+1) or backward (-1) at the project frame rate. */
    fun stepFrame(direction: Int) {
        val s = _state.value
        val summary = s.summary ?: return
        val fps = (summary.fps.toFloatOrNull() ?: 30f).coerceAtLeast(1f)
        setTime(s.timeMs + direction * 1000f / fps)
    }

    fun setHidden(hidden: Boolean) {
        val id = _state.value.selectedId ?: return
        mutate(JSONObject().put("op", "setHidden").put("id", id).put("hidden", hidden))
    }

    fun toggleLayerHidden(layerId: Long, hidden: Boolean) {
        mutate(JSONObject().put("op", "setHidden").put("id", layerId).put("hidden", hidden))
    }

    fun renameProject(title: String) {
        if (title.isBlank()) return
        mutate(JSONObject().put("op", "setProjectTitle").put("title", title.trim()))
    }

    fun setTextContent(content: String) {
        val id = _state.value.selectedId ?: return
        mutate(JSONObject().put("op", "setTextContent").put("id", id).put("content", content))
    }

    fun setFillColor(hex: String) {
        val id = _state.value.selectedId ?: return
        mutate(JSONObject().put("op", "setFillColor").put("id", id).put("value", hex))
    }

    /** Timeline drag: move a keyframe of [layerId] from normalised time [from] to [to]. */
    fun moveLayerKeyframe(layerId: Long, from: Float, to: Float) {
        mutate(
            JSONObject().put("op", "moveKeyframe").put("id", layerId)
                .put("target", JSONObject().put("kind", "transformAll").put("param", ""))
                .put("from", from.toDouble()).put("to", to.toDouble())
        )
    }

    /** Timeline resize: change the time window of a layer. */
    fun setLayerTiming(layerId: Long, startMs: Float, endMs: Float) {
        if (endMs <= startMs) return
        mutate(JSONObject().put("op", "setTiming").put("id", layerId).put("startTime", startMs).put("endTime", endMs))
    }

    /** Parent picker: parent (or unparent with null) the selected layer. */
    fun setParent(parentId: Long?) {
        val id = _state.value.selectedId ?: return
        val op = JSONObject().put("op", "setParent").put("id", id)
        if (parentId == null) op.put("parent", JSONObject.NULL) else op.put("parent", parentId)
        mutate(op)
    }

    /** Shape parameter slider / field (e.g. cornerRadius, sideCount). */
    fun setShapeParam(param: String, value: String) {
        val id = _state.value.selectedId ?: return
        mutate(JSONObject().put("op", "shapeParam").put("id", id).put("param", param).put("value", value))
    }

    fun addEffect(effectId: String) {
        val id = _state.value.selectedId ?: return
        mutate(JSONObject().put("op", "effectAdd").put("id", id).put("effect", effectId))
    }

    fun removeEffect(effectId: String) {
        val id = _state.value.selectedId ?: return
        mutate(JSONObject().put("op", "effectRemove").put("id", id).put("effect", effectId))
    }

    fun setEffectParam(effectId: String, param: String, value: String) {
        val id = _state.value.selectedId ?: return
        mutate(JSONObject().put("op", "effectParam").put("id", id).put("effect", effectId).put("param", param).put("value", value))
    }

    // ---------------------------------------------------------------- undo / redo

    fun undo() {
        val s = _state.value
        val prev = undoStack.removeLastOrNull() ?: return
        redoStack.addLast(s.xml)
        _state.value = s.copy(xml = prev, dirty = true, error = null, message = "Undo", undoDepth = undoStack.size, redoDepth = redoStack.size)
        refresh()
    }

    fun redo() {
        val s = _state.value
        val next = redoStack.removeLastOrNull() ?: return
        undoStack.addLast(s.xml)
        _state.value = s.copy(xml = next, dirty = true, error = null, message = "Redo", undoDepth = undoStack.size, redoDepth = redoStack.size)
        refresh()
    }

    // ---------------------------------------------------------------- rendering

    private fun previewSize(summary: SceneSummary): Pair<Int, Int> {
        val maxDim = 480f
        val scale = (maxDim / maxOf(summary.width, summary.height).toFloat()).coerceAtMost(1f)
        return Pair((summary.width * scale).toInt().coerceAtLeast(1), (summary.height * scale).toInt().coerceAtLeast(1))
    }

    private fun refresh(render: Boolean = true) {
        val s = _state.value
        if (s.xml.isBlank()) return
        renderJob?.cancel()
        renderJob = viewModelScope.launch {
            try {
                _state.value = _state.value.copy(busy = true)
                val summary = withContext(Dispatchers.Default) { RustEngine.summaryAt(s.xml, s.timeMs) }
                val selected = _state.value.selectedId?.takeIf { id -> summary.layers.any { it.id == id } }
                val validIds = summary.layers.map { it.id }.toSet()
                val selIds = _state.value.selectedIds.filter { it in validIds }.toSet()
                _state.value = _state.value.copy(
                    summary = summary, selectedId = selected, busy = false,
                    selectedIds = selIds, multiSelect = _state.value.multiSelect && selIds.isNotEmpty(),
                )
                if (render) {
                    renderPreview()
                    renderThumbs()
                }
            } catch (e: RuntimeException) {
                _state.value = _state.value.copy(error = e.message ?: "engine error", busy = false)
            }
        }
    }

    private fun renderPreview() {
        val s = _state.value
        val summary = s.summary ?: return
        val (w, h) = previewSize(summary)
        viewModelScope.launch {
            try {
                val (png, report) = withContext(Dispatchers.Default) {
                    val assets = loadAssets(s.xml)
                    val bytes = if (assets.isEmpty()) RustEngine.renderPng(s.xml, s.timeMs, w, h)
                    else RustEngine.renderPngWithAssets(s.xml, s.timeMs, w, h, assets)
                    val rep = RustEngine.renderReport(s.xml, s.timeMs, w, h)
                    Pair(bytes, rep)
                }
                _state.value = _state.value.copy(framePng = png, report = report)
            } catch (e: RuntimeException) {
                _state.value = _state.value.copy(error = e.message ?: "render error")
            }
        }
    }

    private var thumbJob: Job? = null

    /** Timeline thumbnail strip: render every layer alone at its mid time (64px wide PNG). */
    private fun renderThumbs() {
        val s = _state.value
        val summary = s.summary ?: return
        val xml = s.xml
        thumbJob?.cancel()
        thumbJob = viewModelScope.launch {
            try {
                val tw = 64
                val th = (64 * summary.height / summary.width.coerceAtLeast(1)).coerceIn(24, 128)
                val thumbs = withContext(Dispatchers.Default) {
                    val map = HashMap<Long, ByteArray>()
                    for (l in summary.layers.reversed()) {
                        val t = ((l.startTime + l.endTime) / 2f).coerceAtLeast(0f)
                        runCatching { RustEngine.renderLayerPng(xml, l.id, t, tw, th) }.getOrNull()?.let { map[l.id] = it }
                    }
                    map
                }
                _state.value = _state.value.copy(layerThumbs = thumbs)
            } catch (e: Exception) {
                // thumbnails are a preview aid; a failure leaves the bars without thumbnails
            }
        }
    }

    /** Decode every media file referenced by the scene (`<fillImage value="..."/>`) into RGBA8 rasters. */
    private fun loadAssets(xml: String): Map<String, RustEngine.AssetRaster> {
        val out = HashMap<String, RustEngine.AssetRaster>()
        val re = Regex("<fillImage[^>]*value=\"([^\"]+)\"")
        for (m in re.findAll(xml)) {
            val src = m.groupValues[1]
            if (out.containsKey(src)) continue
            val f = resolveMedia(src) ?: continue
            val bmp = try { BitmapFactory.decodeFile(f.absolutePath) } catch (e: Exception) { null } ?: continue
            val w = bmp.width
            val h = bmp.height
            if (w <= 0 || h <= 0 || w > 4096 || h > 4096) {
                bmp.recycle()
                continue
            }
            val pixels = IntArray(w * h)
            bmp.getPixels(pixels, 0, w, 0, 0, w, h)
            val bytes = ByteArray(w * h * 4)
            for (i in pixels.indices) {
                val p = pixels[i]
                bytes[i * 4] = ((p shr 16) and 0xFF).toByte()
                bytes[i * 4 + 1] = ((p shr 8) and 0xFF).toByte()
                bytes[i * 4 + 2] = (p and 0xFF).toByte()
                bytes[i * 4 + 3] = ((p ushr 24) and 0xFF).toByte()
            }
            bmp.recycle()
            out[src] = RustEngine.AssetRaster(bytes, w, h)
        }
        return out
    }

    /** Resolve a media reference from the scene XML: relative to app files dir, or an absolute path. */
    private fun resolveMedia(src: String): File? {
        val direct = File(src)
        if (direct.isAbsolute && direct.exists()) return direct
        val f = File(getApplication<Application>().filesDir, src)
        return if (f.exists()) f else null
    }
}
