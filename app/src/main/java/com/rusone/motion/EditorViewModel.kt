package com.rusone.motion

import android.app.Application
import android.graphics.Bitmap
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
            val bytes = RustEngine.renderPng(s.xml, s.timeMs, summary.exportWidth, summary.exportHeight)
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
            val bytes = RustEngine.renderGif(s.xml, fps, summary.exportWidth, summary.exportHeight)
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
                    Mp4Exporter.encode(out, w, h, safeFps, count, bitrate, { i ->
                        RustEngine.renderFrame(xml, i * 1000f / safeFps, w, h)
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
                    for (i in 0 until count) {
                        val t = i * 1000f / safeFps
                        val bytes = if (jpeg) {
                            rgbaToJpeg(RustEngine.renderFrame(xml, t, w, h), w, h, quality)
                        } else {
                            RustEngine.renderPng(xml, t, w, h)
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
                _state.value = _state.value.copy(summary = summary, selectedId = selected, busy = false)
                if (render) renderPreview()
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
                    val bytes = RustEngine.renderPng(s.xml, s.timeMs, w, h)
                    val rep = RustEngine.renderReport(s.xml, s.timeMs, w, h)
                    Pair(bytes, rep)
                }
                _state.value = _state.value.copy(framePng = png, report = report)
            } catch (e: RuntimeException) {
                _state.value = _state.value.copy(error = e.message ?: "render error")
            }
        }
    }
}
