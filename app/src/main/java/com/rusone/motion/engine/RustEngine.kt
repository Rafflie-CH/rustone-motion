// Kotlin/JNI facade for the Rust engine (crates/rusone-jni).
// The native library is built by CI with cargo-ndk and packaged in jniLibs.
package com.rusone.motion.engine

import org.json.JSONArray
import org.json.JSONObject

/** Thrown by the native layer; [message] is the real engine error text. */
class RustEngineError(message: String) : RuntimeException(message)

data class LayerInfo(
    val id: Long,
    val tag: String,
    val label: String,
    val startTime: Float,
    val endTime: Float,
    val hidden: Boolean,
    val effects: Int,
    val animated: Boolean,
    val kfTimes: List<Float>,
    val location: List<Float>,
    val scale: List<Float>,
    val rotation: Float,
    val opacity: Float,
    val blending: String,
    val effectIds: List<String>,
)

data class SceneSummary(
    val title: String,
    val width: Int,
    val height: Int,
    val exportWidth: Int,
    val exportHeight: Int,
    val totalTime: Float,
    val fps: String,
    val ffver: Int,
    val bgcolor: String,
    val layers: List<LayerInfo>,
)

object RustEngine {
    init {
        System.loadLibrary("rusone_jni")
    }

    private external fun nativeVersion(): String
    private external fun nativeNewProject(
        title: String, width: Int, height: Int, totalTimeMs: Float, fps: Float,
    ): String
    private external fun nativeApplyEdits(xml: String, opsJson: String): String
    private external fun nativeNormalizeSceneXml(xml: String): String
    private external fun nativeSceneSummary(xml: String): String
    private external fun nativeSceneSummaryAt(xml: String, timeMs: Float): String
    private external fun nativeCatalogJson(): String
    private external fun nativeRenderFrame(xml: String, timeMs: Float, width: Int, height: Int): ByteArray
    private external fun nativeRenderPng(xml: String, timeMs: Float, width: Int, height: Int): ByteArray
    private external fun nativeRenderReportJson(xml: String, timeMs: Float, width: Int, height: Int): String
    private external fun nativeRenderGif(xml: String, fps: Float, width: Int, height: Int): ByteArray

    fun version(): String = nativeVersion()

    fun newProject(title: String, width: Int, height: Int, totalTimeMs: Float, fps: Float): String =
        nativeNewProject(title, width, height, totalTimeMs, fps)

    fun applyEdits(xml: String, opsJson: String): String = nativeApplyEdits(xml, opsJson)

    fun normalize(xml: String): String = nativeNormalizeSceneXml(xml)

    fun summaryAt(xml: String, timeMs: Float): SceneSummary = parseSummary(nativeSceneSummaryAt(xml, timeMs))

    fun summary(xml: String): SceneSummary = parseSummary(nativeSceneSummary(xml))

    fun renderFrame(xml: String, timeMs: Float, width: Int, height: Int): ByteArray =
        nativeRenderFrame(xml, timeMs, width, height)

    fun renderPng(xml: String, timeMs: Float, width: Int, height: Int): ByteArray =
        nativeRenderPng(xml, timeMs, width, height)

    fun renderReport(xml: String, timeMs: Float, width: Int, height: Int): String =
        nativeRenderReportJson(xml, timeMs, width, height)

    /** Render every frame at [fps] and return animated GIF89a bytes. */
    fun renderGif(xml: String, fps: Float, width: Int, height: Int): ByteArray =
        nativeRenderGif(xml, fps, width, height)

    /** Effect catalogue JSON: array of {id, category, tags, params:[{tag,id,default,min,max,type}]}. */
    fun catalogJson(): String = nativeCatalogJson()

    fun effectIds(): List<String> {
        val arr = JSONArray(catalogJson())
        val out = ArrayList<String>(arr.length())
        for (i in 0 until arr.length()) out.add(arr.getJSONObject(i).getString("id"))
        return out
    }

    private fun parseSummary(json: String): SceneSummary {
        val o = JSONObject(json)
        val arr = o.optJSONArray("elements") ?: JSONArray()
        val layers = ArrayList<LayerInfo>(arr.length())
        for (i in 0 until arr.length()) {
            val e = arr.getJSONObject(i)
            layers.add(
                LayerInfo(
                    id = e.getLong("id"),
                    tag = e.getString("tag"),
                    label = e.getString("label"),
                    startTime = e.getDouble("startTime").toFloat(),
                    endTime = e.getDouble("endTime").toFloat(),
                    hidden = e.getBoolean("hidden"),
                    effects = e.getInt("effects"),
                    animated = e.getBoolean("animated"),
                    kfTimes = e.optJSONArray("kfTimes").let { a ->
                        if (a == null) emptyList() else (0 until a.length()).map { a.getDouble(it).toFloat() }
                    },
                    location = e.optJSONArray("location").let { a ->
                        if (a == null) listOf(0f, 0f, 0f) else (0 until a.length()).map { a.getDouble(it).toFloat() }
                    },
                    scale = e.optJSONArray("scale").let { a ->
                        if (a == null) listOf(1f, 1f) else (0 until a.length()).map { a.getDouble(it).toFloat() }
                    },
                    rotation = e.optDouble("rotation", 0.0).toFloat(),
                    opacity = e.optDouble("opacity", 1.0).toFloat(),
                    blending = e.optString("blending", "normal"),
                    effectIds = e.optJSONArray("effectIds").let { a ->
                        if (a == null) emptyList() else (0 until a.length()).map { a.getString(it) }
                    },
                )
            )
        }
        return SceneSummary(
            title = o.optString("title", ""),
            width = o.optInt("width", 1080),
            height = o.optInt("height", 1920),
            exportWidth = o.optInt("exportWidth", o.optInt("width", 1080)),
            exportHeight = o.optInt("exportHeight", o.optInt("height", 1920)),
            totalTime = o.optDouble("totalTime", 0.0).toFloat(),
            fps = o.optString("fps", "30"),
            ffver = o.optInt("ffver", 106),
            bgcolor = o.optString("bgcolor", "#FFD8D8D8"),
            layers = layers,
        )
    }
}
