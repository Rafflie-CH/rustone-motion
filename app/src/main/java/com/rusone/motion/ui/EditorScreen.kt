package com.rusone.motion.ui

import android.graphics.BitmapFactory
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import android.graphics.Paint
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.rusone.motion.EditorUiState
import com.rusone.motion.EditorViewModel
import com.rusone.motion.R
import com.rusone.motion.engine.KeyframeInfo
import com.rusone.motion.engine.LayerInfo
import com.rusone.motion.engine.RustEngine
import kotlinx.coroutines.launch
import org.json.JSONArray
import java.io.File
import kotlin.math.abs
import kotlin.math.ceil
import kotlin.math.max

// ---------------------------------------------------------------------------------------
// Reference values (decoded resources of com.alightcreative.motion 5.0.273.1028433)
// colours: A10 #ff191b27, A11 #ff141620, A9 #ff202332, A3 #ff242636, A4 #ff2b2f39, A7 #ff2c3046,
// Y1 #ff00ffa8, E1 #ff29e59c, D2 #ff979797, I2 #ff828a93.
// dimens: navBar 42dp, select bar 42dp, play/info bar 46dp, timeline 280dp, panel 200dp,
// add button 73dp, add popup 251dp, timeline row 28dp, header 70dp, trim grip 30dp,
// 100dp per second, shape cell 48dp, blend cell 60x80dp.
// ---------------------------------------------------------------------------------------
private val A10 = Color(0xFF191B27)
private val A11 = Color(0xFF141620)
private val A9 = Color(0xFF202332)
private val A3 = Color(0xFF242636)
private val A4 = Color(0xFF2B2F39)
private val A7 = Color(0xFF2C3046)
private val W1 = Color(0xFFFFFFFF)
private val Y1 = Color(0xFF00FFA8)
private val E1 = Color(0xFF29E59C)
private val D2 = Color(0xFF979797)
private val I2 = Color(0xFF828A93)
private val KEYFRAME = Color(0xFFE07A3C)

private val NAV_H = 42.dp
private val ACTION_H = 42.dp
private val PLAY_H = 46.dp
private val TIMELINE_H = 280.dp
private val PANEL_H = 200.dp
private val ROW_H = 28.dp
private val HEADER_W = 70.dp
private val TOP_SPACE = 42.dp
private val ADD_BTN = 73.dp
private val ADD_POPUP_H = 251.dp
private val TRIM_GRIP = 30.dp
private val DP_PER_SEC = 100f
private val SHAPE_CELL = 48.dp

private val BAR_COLORS = listOf(
    Color(0xFF9ED0E6), Color(0xFFF2C879), Color(0xFFA8D5A2),
    Color(0xFFE6A0C4), Color(0xFFC4B5F0), Color(0xFFF0A48B),
)

private val BLEND_MODES = listOf(
    "normal" to R.string.blend_normal, "multiply" to R.string.blend_multiply, "screen" to R.string.blend_screen,
    "overlay" to R.string.blend_overlay, "darken" to R.string.blend_darken, "lighten" to R.string.blend_lighten,
    "color-dodge" to R.string.blend_color_dodge, "color-burn" to R.string.blend_color_burn,
    "hard-light" to R.string.blend_hard_light, "soft-light" to R.string.blend_soft_light,
    "diff" to R.string.blend_diff, "exclusion" to R.string.blend_exclusion,
    "subtract" to R.string.blend_subtract, "divide" to R.string.blend_divide,
    "hue" to R.string.blend_hue, "saturation" to R.string.blend_saturation,
    "color" to R.string.blend_color, "luminance" to R.string.blend_luminance,
    "linear-burn" to R.string.blend_linear_burn, "linear-dodge" to R.string.blend_linear_dodge,
    "linear-light" to R.string.blend_linear_light, "vivid-light" to R.string.blend_vivid_light,
    "pin-light" to R.string.blend_pin_light, "soft-overlay" to R.string.blend_soft_overlay,
    "darker-color" to R.string.blend_darker_color, "lighter-color" to R.string.blend_lighter_color,
    "mask" to R.string.blend_mask, "clipping-mask" to R.string.blend_clipping_mask, "exclude" to R.string.blend_exclude,
)

private val SHAPE_TEMPLATES = listOf(
    "rect" to R.string.shape_rect, "roundrect" to R.string.shape_roundrect, "callout" to R.string.shape_callout,
    "circle" to R.string.shape_circle, "triangle" to R.string.shape_triangle, "quad" to R.string.shape_quad,
    "penta" to R.string.shape_penta, "poly" to R.string.shape_poly, "star" to R.string.shape_star,
    "multifoil" to R.string.shape_multifoil, "plus" to R.string.shape_plus, "line" to R.string.shape_line,
    "wideline" to R.string.shape_wideline, "arrow" to R.string.shape_arrow, "pie" to R.string.shape_pie,
    "arc" to R.string.shape_arc, "moon" to R.string.shape_moon, "teardrop" to R.string.shape_teardrop,
    "stamp" to R.string.shape_stamp, "testshape" to R.string.shape_testshape,
)

private enum class PanelTab(val label: String) {
    ELEMENTS("Elements"), TRANSFORM("Transform"), FILL("Color"), EFFECTS("Effects"),
    BLEND("Blending"), GRAPH("Graph"), SPEED("Speed"), TIMING("Timing"), TEXT("Text"), SHAPE("Shape"),
}

private fun exportDir(vm: EditorViewModel): File {
    val app = vm.getApplication<android.app.Application>()
    return File(app.getExternalFilesDir(null) ?: app.filesDir, "exports")
}

@Composable
fun EditorScreen(vm: EditorViewModel, state: EditorUiState, onBack: () -> Unit) {
    var tab by remember { mutableStateOf(PanelTab.ELEMENTS) }
    var showAdd by remember { mutableStateOf(false) }
    var showExport by remember { mutableStateOf(false) }
    var showTitle by remember { mutableStateOf(false) }
    val summary = state.summary

    Box(Modifier.fillMaxSize().background(A10).statusBarsPadding()) {
        Column(Modifier.fillMaxSize()) {
            // ---- navBar: 42dp, back 40dp, editable title, time readout.
            Row(
                Modifier.fillMaxWidth().height(NAV_H).background(A10).padding(start = 2.dp, end = 2.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                TextButton(onClick = onBack, modifier = Modifier.width(40.dp), contentPadding = PaddingValues(0.dp)) {
                    Text("‹", color = W1, fontSize = 24.sp)
                }
                Text(
                    text = (summary?.title ?: "Editor") + if (state.dirty) " *" else "",
                    color = W1,
                    fontSize = 14.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f).clickable { showTitle = true }.padding(horizontal = 4.dp),
                )
                Text(formatTime(state.timeMs), color = D2, fontSize = 11.sp, modifier = Modifier.padding(end = 6.dp))
                TextButton(onClick = { showTitle = true }, contentPadding = PaddingValues(horizontal = 6.dp)) {
                    Text(stringResource(R.string.rename), color = D2, fontSize = 11.sp)
                }
            }

            // ---- action bar: 42dp, equal-weight Undo / Redo / Play / Add / Close.
            Row(
                Modifier.fillMaxWidth().height(ACTION_H).background(A9),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                ActionBarButton(stringResource(R.string.undo), state.undoDepth > 0, Modifier.weight(1f)) { vm.undo() }
                ActionBarButton(stringResource(R.string.redo), state.redoDepth > 0, Modifier.weight(1f)) { vm.redo() }
                ActionBarButton(stringResource(if (state.playing) R.string.pause else R.string.play), summary != null, Modifier.weight(1f)) { vm.togglePlay() }
                ActionBarButton(stringResource(R.string.gs_add_title), summary != null, Modifier.weight(1f)) { showAdd = true }
                ActionBarButton(stringResource(R.string.close_button), summary != null, Modifier.weight(1f)) {
                    vm.save()
                    onBack()
                }
            }

            // ---- select bar: 42dp, Y1 #ff00ffa8, shown in multi-select mode.
            if (state.multiSelect) {
                Row(
                    Modifier.fillMaxWidth().height(ACTION_H).background(Y1).padding(horizontal = 2.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        "${state.selectedIds.size} selected",
                        color = Color(0xFF0C0D13),
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Bold,
                        modifier = Modifier.padding(start = 8.dp).weight(1f),
                    )
                    SelectBarButton(stringResource(R.string.group)) { vm.groupSelected() }
                    SelectBarButton(stringResource(R.string.duplicate)) { vm.duplicateMultiSelected() }
                    SelectBarButton(stringResource(R.string.delete)) { vm.deleteMultiSelected() }
                    SelectBarButton(stringResource(R.string.cancel)) { vm.clearMultiSelect() }
                }
            }

            // ---- preview (SurfaceView area in the reference, bg A11).
            PreviewArea(state, Modifier.weight(1f).fillMaxWidth())

            // ---- play bar: 46dp with undo / redo / frame step / play / export + 2dp progress meter.
            if (summary != null) {
                Column(Modifier.fillMaxWidth().height(PLAY_H).background(A9)) {
                    Row(Modifier.weight(1f).fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                        PlayBarButton("↶", state.undoDepth > 0) { vm.undo() }
                        PlayBarButton("↷", state.redoDepth > 0) { vm.redo() }
                        PlayBarButton("⏮", true) { vm.stepFrame(-1) }
                        PlayBarButton(if (state.playing) "⏸" else "▶", true) { vm.togglePlay() }
                        PlayBarButton("⏭", true) { vm.stepFrame(+1) }
                        Spacer(Modifier.weight(1f))
                        TextButton(
                            onClick = { showExport = true },
                            contentPadding = PaddingValues(horizontal = 10.dp),
                        ) { Text(stringResource(R.string.export), color = Y1, fontSize = 13.sp, fontWeight = FontWeight.Bold) }
                    }
                    Box(Modifier.fillMaxWidth().height(2.dp).background(A4)) {
                        val frac = (state.timeMs / summary.totalTime.coerceAtLeast(1f)).coerceIn(0f, 1f)
                        Box(Modifier.fillMaxWidth(frac).height(2.dp).background(Y1))
                    }
                }
            }

            // ---- timeline: 280dp (42dp ruler + 28dp rows, header 70dp, 100dp/s).
            if (summary != null) {
                Timeline(vm, state, Modifier.fillMaxWidth().height(TIMELINE_H))
            }

            // ---- messages
            (state.error ?: state.message)?.let { msg ->
                Row(
                    Modifier.fillMaxWidth().background(if (state.error != null) Color(0xFF3A1E27) else Color(0xFF193A2E)).padding(horizontal = 10.dp, vertical = 2.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        msg,
                        color = if (state.error != null) Color(0xFFFF9DB0) else E1,
                        fontSize = 11.sp,
                        maxLines = 2,
                        modifier = Modifier.weight(1f),
                    )
                    TextButton(onClick = { vm.clearMessage() }, contentPadding = PaddingValues(horizontal = 6.dp)) {
                        Text(stringResource(R.string.close_button), color = D2, fontSize = 10.sp)
                    }
                }
            }

            // ---- element fragment holder: 200dp panel with fragment tabs.
            Column(Modifier.fillMaxWidth().height(PANEL_H).background(A9)) {
                Row(
                    Modifier.fillMaxWidth().height(34.dp).horizontalScroll(rememberScrollState()),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    PanelTab.values().forEach { t ->
                        val selected = t == tab
                        Column(
                            Modifier.clickable { tab = t }.padding(horizontal = 12.dp, vertical = 4.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                        ) {
                            Text(t.label, color = if (selected) E1 else D2, fontSize = 12.sp, fontWeight = if (selected) FontWeight.Bold else FontWeight.Normal)
                            Spacer(Modifier.height(3.dp))
                            Box(Modifier.width(22.dp).height(2.dp).background(if (selected) E1 else Color.Transparent))
                        }
                    }
                }
                HorizontalDivider(thickness = 0.5.dp, color = A7)
                Box(Modifier.fillMaxWidth().weight(1f)) {
                    when (tab) {
                        PanelTab.ELEMENTS -> ElementsTab(vm, state)
                        PanelTab.TRANSFORM -> TransformTab(vm, state)
                        PanelTab.FILL -> FillTab(vm, state)
                        PanelTab.EFFECTS -> EffectsTab(vm, state)
                        PanelTab.BLEND -> BlendTab(vm, state)
                        PanelTab.GRAPH -> GraphTab(vm, state)
                        PanelTab.SPEED -> SpeedTab(vm, state)
                        PanelTab.TIMING -> TimingTab(vm, state)
                        PanelTab.TEXT -> TextTab(vm, state)
                        PanelTab.SHAPE -> ShapeTab(vm, state)
                    }
                }
            }
        }

        // ---- floating add button: 73dp, bottom-right above the panel.
        Box(
            Modifier
                .align(Alignment.BottomEnd)
                .padding(end = 10.dp, bottom = PANEL_H + 34.dp)
                .size(ADD_BTN)
                .clip(RoundedCornerShape(28.dp))
                .background(if (summary != null) Y1 else A4)
                .clickable(enabled = summary != null) { showAdd = true },
            contentAlignment = Alignment.Center,
        ) {
            Text("+", color = Color(0xFF0C0D13), fontSize = 34.sp, fontWeight = FontWeight.Light)
        }

        if (showAdd) {
            AddPopup(vm = vm, onDismiss = { showAdd = false })
        }
        if (showExport) {
            ExportDialog(vm, state, onDismiss = { showExport = false })
        }
        if (showTitle) {
            var title by remember(state.summary?.title) { mutableStateOf(state.summary?.title ?: "") }
            AlertDialog(
                onDismissRequest = { showTitle = false },
                containerColor = A9,
                title = { Text(stringResource(R.string.rename), color = W1, fontSize = 16.sp) },
                text = {
                    OutlinedTextField(value = title, onValueChange = { title = it }, label = { Text(stringResource(R.string.project_name)) }, singleLine = true)
                },
                confirmButton = {
                    TextButton(onClick = { vm.renameProject(title); showTitle = false }) { Text(stringResource(R.string.button_ok), color = Y1) }
                },
                dismissButton = { TextButton(onClick = { showTitle = false }) { Text(stringResource(R.string.cancel), color = D2) } },
            )
        }
    }
}

private fun formatTime(ms: Float): String {
    val totalSec = (ms / 1000f).coerceAtLeast(0f)
    val m = (totalSec / 60f).toInt()
    val s = totalSec - m * 60f
    return String.format("%d:%05.2f", m, s)
}

@Composable
private fun ActionBarButton(label: String, enabled: Boolean, modifier: Modifier = Modifier, onClick: () -> Unit) {
    Box(modifier.fillMaxHeight().clickable(enabled = enabled, onClick = onClick), contentAlignment = Alignment.Center) {
        Text(label, color = if (enabled) W1 else Color(0xFF5A6178), fontSize = 12.sp)
    }
}

@Composable
private fun PlayBarButton(glyph: String, enabled: Boolean, onClick: () -> Unit) {
    Box(Modifier.width(40.dp).fillMaxHeight().clickable(enabled = enabled, onClick = onClick), contentAlignment = Alignment.Center) {
        Text(glyph, color = if (enabled) W1 else Color(0xFF5A6178), fontSize = 17.sp)
    }
}

@Composable
private fun SelectBarButton(label: String, onClick: () -> Unit) {
    Box(
        Modifier.fillMaxHeight().clickable(onClick = onClick).padding(horizontal = 8.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(label, color = Color(0xFF0C0D13), fontSize = 11.sp, fontWeight = FontWeight.Bold)
    }
}

@Composable
private fun PreviewArea(state: EditorUiState, modifier: Modifier) {
    val png = state.framePng
    val bitmap = remember(png) {
        png?.let { runCatching { BitmapFactory.decodeByteArray(it, 0, it.size)?.asImageBitmap() }.getOrNull() }
    }
    var zoom by remember { mutableStateOf(1f) }
    var pan by remember { mutableStateOf(Offset.Zero) }
    Box(
        modifier
            .background(A11)
            .clipToBounds()
            .pointerInput(Unit) {
                detectTransformGestures { _, panChange, zoomChange, _ ->
                    zoom = (zoom * zoomChange).coerceIn(0.5f, 8f)
                    pan += panChange
                }
            },
        contentAlignment = Alignment.Center,
    ) {
        if (bitmap != null) {
            Image(
                bitmap = bitmap,
                contentDescription = stringResource(R.string.preview_normal),
                modifier = Modifier
                    .fillMaxSize()
                    .graphicsLayer {
                        scaleX = zoom
                        scaleY = zoom
                        translationX = pan.x
                        translationY = pan.y
                    },
                contentScale = ContentScale.Fit,
            )
        } else {
            Text(stringResource(R.string.preview_normal), color = Color(0xFF5A6178), fontSize = 12.sp)
        }
        if (state.playing) {
            Text("▶", color = Color(0xCCFFFFFF), fontSize = 12.sp, modifier = Modifier.align(Alignment.TopEnd).padding(8.dp))
        }
    }
}

/** Timeline: 280dp tall, 70dp header, 42dp ruler, 28dp rows, 100dp/s, 1.5dp playhead, 30dp trim grips. */
@Composable
private fun Timeline(vm: EditorViewModel, state: EditorUiState, modifier: Modifier) {
    val summary = state.summary ?: return
    val layers = remember(summary) { summary.layers.reversed() }
    val total = summary.totalTime.coerceAtLeast(1f)
    val selectedId = state.selectedId
    val timeMs = state.timeMs
    val density = LocalDensity.current
    val rowPx = with(density) { ROW_H.toPx() }
    val topPx = with(density) { TOP_SPACE.toPx() }
    val pxPerSec = with(density) { DP_PER_SEC.dp.toPx() }
    val pxPerMs = pxPerSec / 1000f
    val gripPx = with(density) { TRIM_GRIP.toPx() }
    val hScroll = rememberScrollState()
    val rowScroll = rememberScrollState()
    val scope = rememberCoroutineScope()
    val thumbs = state.layerThumbs
    val thumbBitmaps = remember(thumbs) {
        thumbs.mapValues { (_, b) -> runCatching { BitmapFactory.decodeByteArray(b, 0, b.size)?.asImageBitmap() }.getOrNull() }
    }
    val labelPaint = remember(density) {
        Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = android.graphics.Color.argb(150, 255, 255, 255)
            textSize = with(density) { 10.sp.toPx() }
        }
    }
    val barLabelPaint = remember(density) {
        Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = android.graphics.Color.BLACK
            textSize = with(density) { 11.sp.toPx() }
        }
    }

    Row(modifier.background(A10)) {
        // ---- fixed 70dp header column
        Column(Modifier.width(HEADER_W).fillMaxHeight().background(A9)) {
            Box(Modifier.fillMaxWidth().height(TOP_SPACE), contentAlignment = Alignment.CenterStart) {
                Text(formatTime(timeMs), color = D2, fontSize = 10.sp, modifier = Modifier.padding(start = 6.dp))
            }
            Column(Modifier.fillMaxWidth().weight(1f).verticalScroll(rowScroll)) {
                layers.forEachIndexed { i, layer ->
                    val show = !layer.hidden
                    Row(
                        Modifier.fillMaxWidth().height(ROW_H)
                            .background(if (layer.id == selectedId) A3 else Color.Transparent)
                            .clickable { vm.select(layer.id) },
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Box(
                            Modifier.width(26.dp).fillMaxHeight().clickable { vm.toggleLayerHidden(layer.id, !layer.hidden) },
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(if (show) "●" else "○", color = if (show) E1 else Color(0xFF5A6178), fontSize = 11.sp)
                        }
                        Text(
                            layer.label,
                            color = if (layer.id == selectedId) W1 else Color(0xFFC6CBD6),
                            fontSize = 9.sp,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f),
                        )
                        if (layer.effects > 0) Text("fx", color = KEYFRAME, fontSize = 8.sp, modifier = Modifier.padding(end = 2.dp))
                    }
                }
            }
        }
        // ---- scrollable track area
        BoxWithConstraints(Modifier.weight(1f).fillMaxHeight().background(A11)) {
            val viewportDp = maxWidth
            val neededDp = (total / 1000f * DP_PER_SEC).dp + 40.dp
            val trackDp = if (viewportDp > neededDp) viewportDp else neededDp
            Box(Modifier.fillMaxSize().horizontalScroll(hScroll)) {
                Canvas(
                    Modifier
                        .width(trackDp)
                        .fillMaxHeight()
                        .pointerInput(layers, total, selectedId) {
                            detectTapGestures { off ->
                                if (off.y < topPx) {
                                    vm.setTime((off.x / pxPerMs).coerceIn(0f, total))
                                } else {
                                    val idx = ((off.y - topPx + rowScroll.value) / rowPx).toInt()
                                    layers.getOrNull(idx)?.let { vm.select(it.id) }
                                }
                            }
                        }
                        .pointerInput(layers, total, selectedId, pxPerMs, topPx, rowPx, gripPx) {
                            var mode = 0 // 0 none, 1 scrub, 2 keyframe, 3 trim start, 4 trim end, 5 scroll
                            var dragLayerId = -1L
                            var dragStart = 0f
                            var dragSpan = 1f
                            var kfFrom = 0f
                            var startT = 0f
                            var endT = 0f
                            detectDragGestures(
                                onDragStart = { off ->
                                    mode = 0
                                    if (off.y < topPx) {
                                        mode = 1
                                    } else {
                                        val idx = ((off.y - topPx + rowScroll.value) / rowPx).toInt()
                                        val layer = layers.getOrNull(idx)
                                        if (layer != null) {
                                            val span = (layer.endTime - layer.startTime).coerceAtLeast(1f)
                                            val x0 = layer.startTime * pxPerMs
                                            val x1 = layer.endTime * pxPerMs
                                            var best = Float.MAX_VALUE
                                            var bestT: Float? = null
                                            layer.kfTimes.forEach { t ->
                                                val cx = (layer.startTime + t * span) * pxPerMs
                                                val d = abs(off.x - cx)
                                                if (d < 16f * density.density && d < best) {
                                                    best = d
                                                    bestT = t
                                                }
                                            }
                                            if (bestT != null) {
                                                mode = 2
                                                dragLayerId = layer.id
                                                dragStart = layer.startTime
                                                dragSpan = span
                                                kfFrom = bestT!!
                                            } else if (layer.id == selectedId) {
                                                startT = layer.startTime
                                                endT = layer.endTime
                                                dragLayerId = layer.id
                                                if (abs(off.x - x0) <= gripPx) mode = 3
                                                else if (abs(off.x - x1) <= gripPx) mode = 4
                                            }
                                            if (mode == 0) {
                                                // drag on the bar body: horizontal timeline scroll
                                                mode = 5
                                            }
                                        }
                                    }
                                    if (mode == 1) vm.setTime((off.x / pxPerMs).coerceIn(0f, total))
                                },
                                onDrag = { change, dragAmount ->
                                    val t = (change.position.x / pxPerMs).coerceIn(0f, total)
                                    when (mode) {
                                        1 -> vm.setTime(t)
                                        2 -> {
                                            val nt = ((t - dragStart) / dragSpan).coerceIn(0f, 1f)
                                            if (abs(nt - kfFrom) > 0.004f) {
                                                vm.moveLayerKeyframe(dragLayerId, kfFrom, nt)
                                                kfFrom = nt
                                            }
                                        }
                                        3 -> if (t > 1f && t < endT - 10f) vm.setLayerTiming(dragLayerId, t, endT)
                                        4 -> if (t < total && t > startT + 10f) vm.setLayerTiming(dragLayerId, startT, t)
                                        5 -> scope.launch {
                                            if (abs(dragAmount.y) > abs(dragAmount.x)) rowScroll.scrollBy(-dragAmount.y)
                                            else hScroll.scrollBy(-dragAmount.x)
                                        }
                                        else -> {}
                                    }
                                    change.consume()
                                },
                                onDragEnd = { mode = 0 },
                                onDragCancel = { mode = 0 },
                            )
                        },
                ) {
                    val w = size.width
                    val h = size.height
                    // Ruler ticks: frame 5dp, half second 12dp, second 18dp (reference dimen values).
                    val tickFrame = 5.dp.toPx()
                    val tickHalf = 12.dp.toPx()
                    val tickSec = 18.dp.toPx()
                    val halfStepPx = pxPerSec / 2f
                    val frameStepPx = pxPerSec / (summary.fps.toFloatOrNull() ?: 30f)
                    var s = 0
                    while (s * pxPerSec <= w) {
                        val x = s * pxPerSec
                        drawLine(Color(0xFF5A6178), Offset(x, 0f), Offset(x, tickSec), strokeWidth = 1.dp.toPx())
                        drawContext.canvas.nativeCanvas.drawText("${s}s", x + 3.dp.toPx(), tickSec + 12.dp.toPx(), labelPaint)
                        if (x + halfStepPx <= w) {
                            drawLine(Color(0xFF3A4058), Offset(x + halfStepPx, 0f), Offset(x + halfStepPx, tickHalf), strokeWidth = 1.dp.toPx())
                        }
                        if (frameStepPx >= 4.dp.toPx()) {
                            var fx = x + frameStepPx
                            while (fx < x + pxPerSec && fx <= w) {
                                drawLine(Color(0xFF2C3046), Offset(fx, 0f), Offset(fx, tickFrame), strokeWidth = 1.dp.toPx())
                                fx += frameStepPx
                            }
                        }
                        s++
                    }
                    // Rows (scrolled vertically together with the header column, clipped
                    // to the area below the ruler so they never paint over the ticks).
                    val rowOffset = rowScroll.value.toFloat()
                    clipRect(left = 0f, top = topPx, right = w, bottom = h) {
                    layers.forEachIndexed { i, layer ->
                        val y = topPx + i * rowPx + 2.dp.toPx() - rowOffset
                        val barH = rowPx - 4.dp.toPx()
                        val x0 = layer.startTime * pxPerMs
                        val x1 = layer.endTime * pxPerMs
                        val barW = (x1 - x0).coerceAtLeast(2f)
                        val color = BAR_COLORS[i % BAR_COLORS.size]
                        val selected = layer.id == selectedId
                        drawRoundRect(
                            color = if (layer.hidden) color.copy(alpha = 0.3f) else color,
                            topLeft = Offset(x0, y),
                            size = Size(barW, barH),
                            cornerRadius = CornerRadius(1.5.dp.toPx()),
                        )
                        if (selected) {
                            drawRoundRect(
                                color = W1,
                                topLeft = Offset(x0, y),
                                size = Size(barW, barH),
                                cornerRadius = CornerRadius(1.5.dp.toPx()),
                                style = androidx.compose.ui.graphics.drawscope.Stroke(width = 1.5.dp.toPx()),
                            )
                            // 30dp trim grips at both ends
                            drawRect(W1.copy(alpha = 0.28f), Offset(x0, y), Size(gripPx.coerceAtMost(barW / 2f), barH))
                            drawRect(W1.copy(alpha = 0.28f), Offset(x1 - gripPx.coerceAtMost(barW / 2f), y), Size(gripPx.coerceAtMost(barW / 2f), barH))
                        }
                        // Thumbnail strip: the layer rendered alone at its mid time, tiled across the bar.
                        val bmp = thumbBitmaps[layer.id]
                        if (bmp != null && barW > 8.dp.toPx() && barH > 6.dp.toPx()) {
                            val pad = 1.dp.toPx()
                            val th = (barH - 2 * pad).coerceAtLeast(1f)
                            val tw = th * bmp.width / bmp.height.coerceAtLeast(1).toFloat()
                            clipRect(left = x0 + pad, top = y + pad, right = x1 - pad, bottom = y + barH - pad) {
                                var tx = x0 + pad
                                val limit = x1 - pad
                                var guard = 0
                                while (tx < limit && guard < 400) {
                                    drawImage(
                                        image = bmp,
                                        srcOffset = IntOffset.Zero,
                                        srcSize = IntSize(bmp.width, bmp.height),
                                        dstOffset = IntOffset(tx.toInt(), (y + pad).toInt()),
                                        dstSize = IntSize(tw.toInt().coerceAtLeast(1), th.toInt().coerceAtLeast(1)),
                                    )
                                    tx += tw + pad
                                    guard++
                                }
                            }
                        }
                        if (barW > 36.dp.toPx()) {
                            drawContext.canvas.nativeCanvas.drawText(layer.label, x0 + 6.dp.toPx(), y + barH * 0.72f, barLabelPaint)
                        }
                        if (layer.clippingMask) {
                            drawContext.canvas.nativeCanvas.drawText("↙", x1 - 12.dp.toPx(), y + barH * 0.75f, barLabelPaint)
                        }
                        // Keyframe diamonds
                        val span = layer.endTime - layer.startTime
                        layer.kfTimes.forEach { t ->
                            val cx = (layer.startTime + t * span) * pxPerMs
                            val cy = y + barH / 2f
                            val r = 3.5.dp.toPx()
                            rotate(45f, Offset(cx, cy)) {
                                drawRect(KEYFRAME, Offset(cx - r, cy - r), Size(r * 2f, r * 2f))
                            }
                        }
                        if (y > h || y + rowPx < topPx) return@forEachIndexed
                    }
                    }
                    // Playhead (1.5dp wide)
                    val px = timeMs * pxPerMs
                    drawLine(W1, Offset(px, 0f), Offset(px, h), strokeWidth = 1.5.dp.toPx())
                    drawCircle(W1, radius = 4.dp.toPx(), center = Offset(px, 4.dp.toPx()))
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// Add popup: 251dp tall, 48dp shape cells, tabs Shape / Media / Audio / Object / Templates.
// ---------------------------------------------------------------------------------------
@Composable
private fun AddPopup(vm: EditorViewModel, onDismiss: () -> Unit) {
    var tab by remember { mutableStateOf(0) }
    val imagePicker = rememberLauncherForActivityResult(ActivityResultContracts.GetContent()) { uri ->
        if (uri != null) {
            vm.importMedia(uri, "image")
            onDismiss()
        }
    }
    val audioPicker = rememberLauncherForActivityResult(ActivityResultContracts.GetContent()) { uri ->
        if (uri != null) {
            vm.importMedia(uri, "audio")
            onDismiss()
        }
    }
    val tabs = listOf(stringResource(R.string.shape), "Media", "Audio", "Object", "Templates")
    Box(Modifier.fillMaxSize().background(Color(0x99000000)).clickable { onDismiss() }) {
        Column(
            Modifier
                .align(Alignment.BottomCenter)
                .fillMaxWidth()
                .height(ADD_POPUP_H)
                .background(A9)
                .pointerInput(Unit) { detectTapGestures { } }
                .padding(horizontal = 10.dp, vertical = 6.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(stringResource(R.string.gs_add_title), color = W1, fontSize = 15.sp, fontWeight = FontWeight.Bold, modifier = Modifier.weight(1f))
                tabs.forEachIndexed { i, label ->
                    Column(
                        Modifier.clickable { tab = i }.padding(horizontal = 8.dp, vertical = 2.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        Text(label, color = if (tab == i) E1 else D2, fontSize = 10.sp, fontWeight = FontWeight.Bold)
                    }
                }
                TextButton(onClick = onDismiss, contentPadding = PaddingValues(horizontal = 6.dp)) {
                    Text(stringResource(R.string.close_button), color = D2, fontSize = 11.sp)
                }
            }
            when (tab) {
                0 -> LazyVerticalGrid(
                    columns = GridCells.Adaptive(minSize = 58.dp),
                    modifier = Modifier.fillMaxSize().padding(top = 4.dp),
                ) {
                    items(SHAPE_TEMPLATES) { (tpl, nameRes) ->
                        Column(
                            Modifier.padding(4.dp).clickable { vm.addShape(tpl); onDismiss() },
                            horizontalAlignment = Alignment.CenterHorizontally,
                        ) {
                            Box(Modifier.size(SHAPE_CELL).background(A3, RoundedCornerShape(4.dp)), contentAlignment = Alignment.Center) {
                                Text(tpl.take(2).uppercase(), color = Y1, fontSize = 13.sp, fontWeight = FontWeight.Bold)
                            }
                            Text(stringResource(nameRes), color = D2, fontSize = 8.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                    }
                }
                1 -> Column(Modifier.fillMaxSize(), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.Center) {
                    Button(
                        onClick = { imagePicker.launch("image/*") },
                        colors = ButtonDefaults.buttonColors(containerColor = E1, contentColor = Color(0xFF0C0D13)),
                    ) { Text("Import Image") }
                    Text(
                        "Picks an image (PNG, JPEG, GIF, WebP). The file is copied into the project media folder and added as an image layer that renders through the Rust engine. Change the fill later in the Color tab.",
                        color = I2, fontSize = 10.sp, modifier = Modifier.padding(top = 6.dp, start = 16.dp, end = 16.dp),
                    )
                }
                2 -> Column(Modifier.fillMaxSize(), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.Center) {
                    Button(
                        onClick = { audioPicker.launch("audio/*") },
                        colors = ButtonDefaults.buttonColors(containerColor = E1, contentColor = Color(0xFF0C0D13)),
                    ) { Text("Import Audio") }
                    Text(
                        "Picks an audio file, copies it into the project media folder and adds an audio layer (src, gain track, timeline row, project package export). Audio playback is not implemented yet.",
                        color = I2, fontSize = 10.sp, modifier = Modifier.padding(top = 6.dp, start = 16.dp, end = 16.dp),
                    )
                }
                3 -> Row(
                    Modifier.fillMaxSize(),
                    horizontalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterHorizontally),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(horizontalAlignment = Alignment.CenterHorizontally) {
                        Button(
                            onClick = { vm.addText("Text"); onDismiss() },
                            colors = ButtonDefaults.buttonColors(containerColor = E1, contentColor = Color(0xFF0C0D13)),
                        ) { Text(stringResource(R.string.text)) }
                        Text("Adds a text layer at the canvas centre.", color = I2, fontSize = 10.sp, modifier = Modifier.padding(top = 4.dp))
                    }
                    Column(horizontalAlignment = Alignment.CenterHorizontally) {
                        Button(
                            onClick = { vm.addNull(); onDismiss() },
                            colors = ButtonDefaults.buttonColors(containerColor = E1, contentColor = Color(0xFF0C0D13)),
                        ) { Text(stringResource(R.string.string_null)) }
                        Text("Adds a null object layer (parent for other layers).", color = I2, fontSize = 10.sp, modifier = Modifier.padding(top = 4.dp))
                    }
                }
                else -> Row(
                    Modifier.fillMaxSize(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp, Alignment.CenterHorizontally),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    listOf(
                        Triple("title", "Title Card", "Centred title that fades and scales in."),
                        Triple("lower_third", "Lower Third", "Sliding bar with a caption, grouped."),
                        Triple("color_pop", "Color Pop", "Circle that pops and pulses."),
                    ).forEach { (id, name, desc) ->
                        Column(Modifier.width(104.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                            Button(
                                onClick = { vm.applyTemplate(id); onDismiss() },
                                colors = ButtonDefaults.buttonColors(containerColor = E1, contentColor = Color(0xFF0C0D13)),
                                contentPadding = PaddingValues(horizontal = 8.dp, vertical = 4.dp),
                            ) { Text(name, fontSize = 11.sp) }
                            Text(desc, color = I2, fontSize = 9.sp, modifier = Modifier.padding(top = 4.dp))
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// Export dialog: formats from reference strings (Video, GIF, PNG/JPEG sequence, XML embedded).
// ---------------------------------------------------------------------------------------
@Composable
private fun ExportDialog(vm: EditorViewModel, state: EditorUiState, onDismiss: () -> Unit) {
    val summary = state.summary ?: return
    var fpsText by remember { mutableStateOf(summary.fps.ifBlank { "30" }) }
    var qualityText by remember { mutableStateOf("90") }
    val fps = fpsText.toFloatOrNull() ?: 30f
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = A9,
        title = { Text(stringResource(R.string.export_and_share), color = W1, fontSize = 16.sp) },
        text = {
            Column(Modifier.horizontalScroll(rememberScrollState()).width(300.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text("${stringResource(R.string.export_res)}: ${summary.exportWidth}x${summary.exportHeight}", color = D2, fontSize = 11.sp)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                    PanelField(stringResource(R.string.frame_rate), fpsText, { fpsText = it })
                    PanelField(stringResource(R.string.quality), qualityText, { qualityText = it })
                }
                HorizontalDivider(color = A7)
                ExportRow(stringResource(R.string.video) + " (MP4)") {
                    val dir = exportDir(vm)
                    vm.exportMp4(dir, fps)
                }
                ExportRow(stringResource(R.string.gif)) {
                    vm.exportGif(exportDir(vm), fps)
                }
                ExportRow(stringResource(R.string.export_png_seq)) {
                    vm.exportSequence(exportDir(vm), fps, jpeg = false)
                }
                ExportRow(stringResource(R.string.export_jpeg_seq)) {
                    vm.exportSequence(exportDir(vm), fps, jpeg = true, quality = (qualityText.toIntOrNull() ?: 90))
                }
                ExportRow(stringResource(R.string.export_xml_embed)) {
                    vm.exportXml(exportDir(vm))
                }
                ExportRow(stringResource(R.string.export_project_package)) {
                    vm.exportProjectPackage(exportDir(vm))
                }
                ExportRow(stringResource(R.string.export_current_frame_png)) {
                    vm.exportPng(exportDir(vm))
                }
                (state.error ?: state.message)?.let {
                    Text(it, color = if (state.error != null) Color(0xFFFF9DB0) else E1, fontSize = 11.sp)
                }
                if (state.busy) {
                    Text("${stringResource(R.string.exporting_video)}…", color = Y1, fontSize = 11.sp)
                }
                Text("Output folder: ${exportDir(vm).absolutePath}", color = I2, fontSize = 9.sp)
            }
        },
        confirmButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.close_button), color = Y1) } },
    )
}

@Composable
private fun ExportRow(label: String, onClick: () -> Unit) {
    OutlinedButton(
        onClick = onClick,
        modifier = Modifier.fillMaxWidth(),
        contentPadding = PaddingValues(vertical = 6.dp, horizontal = 10.dp),
    ) { Text(label, color = W1, fontSize = 12.sp) }
}

// ---------------------------------------------------------------------------------------
// Panel fragments
// ---------------------------------------------------------------------------------------
@Composable
private fun ElementsTab(vm: EditorViewModel, state: EditorUiState) {
    val layers = state.summary?.layers?.reversed() ?: emptyList()
    if (layers.isEmpty()) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text("Tap + to add a shape, text, image, audio, null object or template. Long-press a layer to multi-select.", color = I2, fontSize = 12.sp)
        }
        return
    }
    val selected = state.selectedId
    LazyColumn(Modifier.fillMaxSize()) {
        items(layers, key = { it.id }) { layer ->
            val sel = layer.id == selected
            val checked = state.multiSelect && state.selectedIds.contains(layer.id)
            Row(
                Modifier.fillMaxWidth().height(30.dp)
                    .background(if (checked) Color(0x3300FFA8) else if (sel) A3 else Color.Transparent)
                    .pointerInput(layer.id, state.multiSelect) {
                        detectTapGestures(
                            onTap = { if (state.multiSelect) vm.toggleMultiSelect(layer.id) else vm.select(layer.id) },
                            onLongPress = { if (state.multiSelect) vm.toggleMultiSelect(layer.id) else vm.enterMultiSelect(layer.id) },
                        )
                    }
                    .padding(horizontal = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(4.dp),
            ) {
                if (state.multiSelect) {
                    Text(if (checked) "☑" else "☐", color = if (checked) Y1 else D2, fontSize = 13.sp)
                }
                Box(
                    Modifier.size(24.dp).clickable { vm.toggleLayerHidden(layer.id, !layer.hidden) },
                    contentAlignment = Alignment.Center,
                ) { Text(if (layer.hidden) "○" else "●", color = if (layer.hidden) Color(0xFF5A6178) else E1, fontSize = 11.sp) }
                Text(layer.label, color = if (sel) W1 else Color(0xFFC6CBD6), fontSize = 12.sp, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
                if (layer.clippingMask) Text("↙", color = Y1, fontSize = 10.sp)
                if (layer.effects > 0) Text("fx${layer.effects}", color = KEYFRAME, fontSize = 10.sp)
                if (layer.animated) Text("kf", color = KEYFRAME, fontSize = 10.sp)
                Text(layer.tag, color = I2, fontSize = 9.sp)
                TextButton(onClick = { vm.select(layer.id); vm.reorderSelected(+1) }, contentPadding = PaddingValues(horizontal = 4.dp), modifier = Modifier.height(26.dp)) { Text("▲", color = D2, fontSize = 9.sp) }
                TextButton(onClick = { vm.select(layer.id); vm.reorderSelected(-1) }, contentPadding = PaddingValues(horizontal = 4.dp), modifier = Modifier.height(26.dp)) { Text("▼", color = D2, fontSize = 9.sp) }
                TextButton(onClick = { vm.select(layer.id); vm.deleteSelected() }, contentPadding = PaddingValues(horizontal = 4.dp), modifier = Modifier.height(26.dp)) { Text("✕", color = Color(0xFFF16586), fontSize = 10.sp) }
            }
        }
    }
}

@Composable
private fun PanelField(label: String, value: String, onChange: (String) -> Unit, numeric: Boolean = true, modifier: Modifier = Modifier) {
    Row(verticalAlignment = Alignment.CenterVertically, modifier = modifier.padding(end = 6.dp)) {
        Text(label, color = D2, fontSize = 10.sp, modifier = Modifier.padding(end = 4.dp))
        BasicTextField(
            value = value,
            onValueChange = { v -> if (!numeric || v.isEmpty() || v == "-" || v.matches(Regex("-?\\d*\\.?\\d*"))) onChange(v) },
            textStyle = TextStyle(color = W1, fontSize = 12.sp),
            singleLine = true,
            keyboardOptions = KeyboardOptions(keyboardType = if (numeric) KeyboardType.Decimal else KeyboardType.Text, imeAction = ImeAction.Done),
            keyboardActions = KeyboardActions(onDone = {}),
            modifier = Modifier.height(26.dp).width(64.dp).background(A3, RoundedCornerShape(3.dp)),
            decorationBox = { inner -> Box(Modifier.fillMaxSize().padding(horizontal = 6.dp), contentAlignment = Alignment.CenterStart) { inner() } },
        )
    }
}

@Composable
private fun CompactSlider(text: String, value: Float, range: ClosedFloatingPointRange<Float>, onChange: (Float) -> Unit) {
    Row(Modifier.fillMaxWidth().height(30.dp).padding(horizontal = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(text, color = D2, fontSize = 10.sp, modifier = Modifier.width(96.dp), maxLines = 1, overflow = TextOverflow.Ellipsis)
        Slider(
            value = value.coerceIn(range.start, range.endInclusive),
            onValueChange = onChange,
            valueRange = range,
            modifier = Modifier.weight(1f).height(26.dp),
        )
    }
}

@Composable
private fun TransformTab(vm: EditorViewModel, state: EditorUiState) {
    val summary = state.summary
    val layer = summary?.layers?.find { it.id == state.selectedId }
    if (summary == null || layer == null) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text("Select a layer to edit its transform.", color = I2, fontSize = 12.sp)
        }
        return
    }
    var name by remember(layer.id) { mutableStateOf(layer.label) }
    var xText by remember(layer.id) { mutableStateOf("%.0f".format(layer.location.getOrElse(0) { 0f })) }
    var yText by remember(layer.id) { mutableStateOf("%.0f".format(layer.location.getOrElse(1) { 0f })) }
    var scaleText by remember(layer.id) { mutableStateOf("%.2f".format(layer.scale.getOrElse(0) { 1f })) }
    var rotText by remember(layer.id) { mutableStateOf("%.0f".format(layer.rotation)) }

    LazyColumn(Modifier.fillMaxSize().padding(top = 4.dp)) {
        item {
            Row(Modifier.fillMaxWidth().padding(horizontal = 8.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                PanelField("X", xText, { xText = it })
                PanelField("Y", yText, { yText = it })
                PanelField(stringResource(R.string.effect_param_scale), scaleText, { scaleText = it })
                PanelField("°", rotText, { rotText = it })
                TextButton(onClick = {
                    vm.renameSelected(name)
                    val x = xText.toFloatOrNull()
                    val y = yText.toFloatOrNull()
                    if (x != null && y != null) vm.setLocation(x, y)
                    scaleText.toFloatOrNull()?.let { vm.setScale(it) }
                    rotText.toFloatOrNull()?.let { vm.setRotation(it) }
                }, contentPadding = PaddingValues(horizontal = 6.dp), modifier = Modifier.height(28.dp)) {
                    Text(stringResource(R.string.apply), color = Y1, fontSize = 11.sp, fontWeight = FontWeight.Bold)
                }
            }
        }
        item { CompactSlider("X ${layer.location.getOrElse(0) { 0f }.toInt()}", layer.location.getOrElse(0) { 0f }, -200f..(summary.width + 200f)) { vm.setLocation(it, layer.location.getOrElse(1) { 0f }) } }
        item { CompactSlider("Y ${layer.location.getOrElse(1) { 0f }.toInt()}", layer.location.getOrElse(1) { 0f }, -200f..(summary.height + 200f)) { vm.setLocation(layer.location.getOrElse(0) { 0f }, it) } }
        item { CompactSlider(if (layer.parent == null) "Parent: none" else "Parent: ${summary.layers.find { it.id == layer.parent }?.label ?: layer.parent}", 0f, 0f..1f) { } }
        item {
            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(horizontal = 8.dp), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                OutlinedButton(onClick = { vm.setParent(null) }, contentPadding = PaddingValues(horizontal = 8.dp, vertical = 2.dp), modifier = Modifier.height(28.dp)) { Text(stringResource(R.string.none), color = D2, fontSize = 10.sp) }
                summary.layers.filter { it.id != layer.id }.take(6).forEach { p ->
                    OutlinedButton(onClick = { vm.setParent(p.id) }, contentPadding = PaddingValues(horizontal = 8.dp, vertical = 2.dp), modifier = Modifier.height(28.dp)) { Text(p.label, color = W1, fontSize = 10.sp) }
                }
            }
        }
        item { CompactSlider("${stringResource(R.string.effect_param_opacity)} ${"%.2f".format(layer.opacity)}", layer.opacity, 0f..1f) { vm.setOpacity(it) } }
        item { CompactSlider("${stringResource(R.string.effect_param_scale)} ${"%.2f".format(layer.scale.getOrElse(0) { 1f })}", layer.scale.getOrElse(0) { 1f }, 0.05f..6f) { vm.setScale(it) } }
        item { CompactSlider("${stringResource(R.string.effect_param_rotation)} ${layer.rotation.toInt()}°", layer.rotation, -360f..360f) { vm.setRotation(it) } }
        item {
            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(horizontal = 8.dp), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                OutlinedButton(onClick = {
                    vm.addKeyframe("transform", "location", "${layer.location.getOrElse(0) { 0f }},${layer.location.getOrElse(1) { 0f }},${layer.location.getOrElse(2) { 0f }}")
                }, contentPadding = PaddingValues(horizontal = 8.dp, vertical = 2.dp), modifier = Modifier.height(28.dp)) { Text("KF ${stringResource(R.string.effect_param_position)}", color = KEYFRAME, fontSize = 10.sp) }
                OutlinedButton(onClick = { vm.addKeyframe("transform", "opacity", layer.opacity.toString()) }, contentPadding = PaddingValues(horizontal = 8.dp, vertical = 2.dp), modifier = Modifier.height(28.dp)) { Text("KF ${stringResource(R.string.effect_param_opacity)}", color = KEYFRAME, fontSize = 10.sp) }
                OutlinedButton(onClick = { vm.addKeyframe("transform", "scale", "${layer.scale.getOrElse(0) { 1f }},${layer.scale.getOrElse(1) { 1f }}") }, contentPadding = PaddingValues(horizontal = 8.dp, vertical = 2.dp), modifier = Modifier.height(28.dp)) { Text("KF ${stringResource(R.string.effect_param_scale)}", color = KEYFRAME, fontSize = 10.sp) }
                OutlinedButton(onClick = { vm.addKeyframe("transform", "rotation", layer.rotation.toString()) }, contentPadding = PaddingValues(horizontal = 8.dp, vertical = 2.dp), modifier = Modifier.height(28.dp)) { Text("KF ${stringResource(R.string.effect_param_rotation)}", color = KEYFRAME, fontSize = 10.sp) }
                OutlinedButton(onClick = { vm.removeKeyframeAtPlayhead() }, contentPadding = PaddingValues(horizontal = 8.dp, vertical = 2.dp), modifier = Modifier.height(28.dp)) { Text("Del KF", color = Color(0xFFF16586), fontSize = 10.sp) }
            }
        }
        item {
            Row(Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 2.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                PanelField("Name", name, { name = it }, numeric = false)
                TextButton(onClick = { vm.renameSelected(name) }, contentPadding = PaddingValues(horizontal = 6.dp), modifier = Modifier.height(28.dp)) { Text(stringResource(R.string.rename), color = Y1, fontSize = 11.sp) }
                Text("KF t=${vm.keyframeTime()?.let { "%.3f".format(it) } ?: "-"}", color = I2, fontSize = 10.sp)
            }
        }
        item {
            Row(Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 2.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                OutlinedButton(onClick = { vm.setClippingMask(true) }, contentPadding = PaddingValues(horizontal = 8.dp, vertical = 2.dp), modifier = Modifier.height(28.dp)) { Text("Set clipping mask", color = W1, fontSize = 10.sp) }
                OutlinedButton(onClick = { vm.setClippingMask(false) }, contentPadding = PaddingValues(horizontal = 8.dp, vertical = 2.dp), modifier = Modifier.height(28.dp)) { Text("Clear clipping mask", color = D2, fontSize = 10.sp) }
            }
        }
    }
}

@Composable
private fun FillTab(vm: EditorViewModel, state: EditorUiState) {
    val layer = state.summary?.layers?.find { it.id == state.selectedId }
    if (layer == null) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { Text("Select a layer to change its fill colour.", color = I2, fontSize = 12.sp) }
        return
    }
    var hex by remember(layer.id, layer.fillColor) { mutableStateOf(layer.fillColor.ifBlank { "#FFFFFFFF" }.trimStart('#')) }
    val swatches = listOf(
        "#FFFFFFFF", "#FF000000", "#FFF16586", "#FFF66A28", "#FFF9DE66", "#FF69FC97", "#FF29E59C",
        "#FF48C3F5", "#FF156AE0", "#FFA772D4", "#FF5236D1", "#FF979797", "#FF191B27", "#FFEE5533", "#FFFFEE88",
    )
    Column(Modifier.fillMaxSize().padding(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text("${stringResource(R.string.fxtag_color)}: ${layer.fillColor.ifBlank { "-" }}", color = D2, fontSize = 11.sp)
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            PanelField("#", hex, { hex = it }, numeric = false)
            Button(
                onClick = { vm.setFillColor("#" + hex.trimStart('#')) },
                contentPadding = PaddingValues(horizontal = 10.dp, vertical = 2.dp),
                modifier = Modifier.height(28.dp),
                colors = ButtonDefaults.buttonColors(containerColor = E1, contentColor = Color(0xFF0C0D13)),
            ) { Text(stringResource(R.string.apply), fontSize = 11.sp) }
            val parsed = runCatching { Color(android.graphics.Color.parseColor("#" + hex.trimStart('#'))) }.getOrNull()
            Box(Modifier.size(26.dp).background(parsed ?: A4, RoundedCornerShape(3.dp)))
        }
        LazyVerticalGrid(columns = GridCells.Fixed(8), modifier = Modifier.fillMaxSize()) {
            items(swatches) { s ->
                Box(
                    Modifier.padding(4.dp).height(24.dp).fillMaxWidth()
                        .background(Color(android.graphics.Color.parseColor(s)), RoundedCornerShape(3.dp))
                        .clickable { vm.setFillColor(s) },
                )
            }
        }
    }
}

private fun shapeParamRange(name: String): ClosedFloatingPointRange<Float> = when (name) {
    "cornerRadius" -> 0f..200f
    "pointCount" -> 2f..30f
    "sideCount" -> 3f..20f
    "perforationSize", "perforationSpacing", "tailWidth" -> 0f..200f
    "offsetAngle", "startAngle", "endAngle" -> -360f..360f
    "lineWidth" -> 1f..200f
    else -> 0f..400f
}

@Composable
private fun ShapeTab(vm: EditorViewModel, state: EditorUiState) {
    val layer = state.summary?.layers?.find { it.id == state.selectedId }
    if (layer == null) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { Text("Select a shape layer to edit its parameters.", color = I2, fontSize = 12.sp) }
        return
    }
    if (layer.shapeParams.isEmpty()) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text("${layer.tag} ${layer.label} has no editable shape parameters in the catalogue.", color = I2, fontSize = 11.sp)
        }
        return
    }
    LazyColumn(Modifier.fillMaxSize().padding(top = 4.dp)) {
        items(layer.shapeParams) { sp ->
            val fv = sp.value.toFloatOrNull()
            if (sp.type == "float" && fv != null) {
                CompactSlider("${sp.name} ${"%.1f".format(fv)}", fv, shapeParamRange(sp.name)) { vm.setShapeParam(sp.name, "%.3f".format(it)) }
            } else {
                Row(Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 2.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    PanelField(sp.name, sp.value, { vm.setShapeParam(sp.name, it) }, numeric = false)
                }
            }
        }
    }
}

@Composable
private fun SpeedTab(vm: EditorViewModel, state: EditorUiState) {
    val layer = state.summary?.layers?.find { it.id == state.selectedId }
    if (layer == null) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { Text("Select a layer to change its playback speed.", color = I2, fontSize = 12.sp) }
        return
    }
    var speedText by remember(layer.id) { mutableStateOf("1.0") }
    Column(Modifier.fillMaxSize().padding(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text("${stringResource(R.string.effect_param_speed)} — remaps time inside the layer window (speed 2 = twice as fast).", color = D2, fontSize = 10.sp)
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            PanelField(stringResource(R.string.effect_param_speed), speedText, { speedText = it })
            OutlinedButton(onClick = { speedText.toFloatOrNull()?.takeIf { it > 0f }?.let { vm.setSpeed(it) } }, contentPadding = PaddingValues(horizontal = 10.dp, vertical = 2.dp), modifier = Modifier.height(28.dp)) {
                Text(stringResource(R.string.apply), color = Y1, fontSize = 11.sp)
            }
        }
    }
}

@Composable
private fun TimingTab(vm: EditorViewModel, state: EditorUiState) {
    val summary = state.summary
    val layer = summary?.layers?.find { it.id == state.selectedId }
    if (summary == null || layer == null) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { Text("Select a layer to edit its start and end time.", color = I2, fontSize = 12.sp) }
        return
    }
    var startText by remember(layer.id) { mutableStateOf(layer.startTime.toInt().toString()) }
    var endText by remember(layer.id) { mutableStateOf(layer.endTime.toInt().toString()) }
    Column(Modifier.fillMaxSize().padding(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text("${stringResource(R.string.timing)} — project duration ${summary.totalTime.toInt()} ms", color = D2, fontSize = 11.sp)
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            PanelField("Start", startText, { startText = it })
            PanelField("End", endText, { endText = it })
            OutlinedButton(onClick = {
                val a = startText.toIntOrNull()
                val b = endText.toIntOrNull()
                if (a != null && b != null) vm.setTiming(a.toFloat(), b.toFloat())
            }, contentPadding = PaddingValues(horizontal = 10.dp, vertical = 2.dp), modifier = Modifier.height(28.dp)) {
                Text(stringResource(R.string.apply), color = Y1, fontSize = 11.sp)
            }
        }
        Text("Drag the bar edges (30dp trim grips) in the timeline to change timing by hand.", color = I2, fontSize = 10.sp)
    }
}

@Composable
private fun TextTab(vm: EditorViewModel, state: EditorUiState) {
    val layer = state.summary?.layers?.find { it.id == state.selectedId }
    if (layer == null) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { Text("Select a text layer to edit its content.", color = I2, fontSize = 12.sp) }
        return
    }
    if (layer.tag != "text") {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { Text("${layer.label} is not a text layer.", color = I2, fontSize = 12.sp) }
        return
    }
    var content by remember(layer.id, layer.text) { mutableStateOf(layer.text) }
    Column(Modifier.fillMaxSize().padding(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        OutlinedTextField(
            value = content,
            onValueChange = { content = it },
            label = { Text(stringResource(R.string.text)) },
            modifier = Modifier.fillMaxWidth().height(56.dp),
            singleLine = true,
        )
        OutlinedButton(onClick = { vm.setTextContent(content) }, contentPadding = PaddingValues(horizontal = 10.dp, vertical = 2.dp), modifier = Modifier.height(28.dp)) {
            Text(stringResource(R.string.apply), color = Y1, fontSize = 11.sp)
        }
    }
}

@Composable
private fun BlendTab(vm: EditorViewModel, state: EditorUiState) {
    val layer = state.summary?.layers?.find { it.id == state.selectedId }
    if (layer == null) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { Text("Select a layer to choose a blend mode.", color = I2, fontSize = 12.sp) }
        return
    }
    // Reference blend_mode.xml cell = 60x80dp with icon + 11sp name.
    LazyVerticalGrid(columns = GridCells.Adaptive(minSize = 60.dp), modifier = Modifier.fillMaxSize().padding(top = 2.dp)) {
        items(BLEND_MODES) { (mode, nameRes) ->
            val selected = layer.blending == mode
            Column(
                Modifier.width(60.dp).height(80.dp).padding(2.dp)
                    .background(if (selected) A3 else Color.Transparent, RoundedCornerShape(3.dp))
                    .clickable { vm.setBlending(mode) },
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.Center,
            ) {
                Canvas(Modifier.size(32.dp)) {
                    val r = CornerRadius(4.dp.toPx())
                    drawRoundRect(
                        color = Color(0xFF3D7BD9),
                        topLeft = Offset(0f, size.height * 0.35f),
                        size = Size(size.width, size.height * 0.65f),
                        cornerRadius = r,
                    )
                    drawRoundRect(
                        color = if (selected) E1 else Color(0xFFE56B4A),
                        topLeft = Offset(0f, 0f),
                        size = Size(size.width, size.height * 0.65f),
                        cornerRadius = r,
                    )
                }
                Text(stringResource(nameRes), color = if (selected) E1 else D2, fontSize = 11.sp, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.padding(top = 3.dp))
            }
        }
    }
}

private fun catalogParams(): Map<String, List<Triple<String, String, String>>> {
    val out = HashMap<String, List<Triple<String, String, String>>>()
    runCatching {
        val arr = JSONArray(RustEngine.catalogJson())
        for (i in 0 until arr.length()) {
            val fx = arr.getJSONObject(i)
            val id = fx.getString("id")
            val ps = fx.optJSONArray("params") ?: continue
            val list = ArrayList<Triple<String, String, String>>()
            for (j in 0 until ps.length()) {
                val p = ps.getJSONObject(j)
                val tag = p.optString("tag", "")
                if (tag == "texture" || tag == "tip" || tag == "section" || tag == "group") continue
                list.add(Triple(p.optString("id", ""), p.optString("default", ""), tag))
            }
            out[id] = list
        }
    }
    return out
}

@Composable
private fun EffectsTab(vm: EditorViewModel, state: EditorUiState) {
    val layer = state.summary?.layers?.find { it.id == state.selectedId }
    val catalog = remember { catalogParams() }
    val allIds = remember { catalog.keys.sorted() }
    var filter by remember { mutableStateOf("") }
    var paramValues by remember { mutableStateOf(HashMap<String, String>()) }

    if (layer == null) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text("Select a layer to add effects.", color = I2, fontSize = 12.sp)
        }
        return
    }

    LazyColumn(Modifier.fillMaxSize().padding(horizontal = 8.dp, vertical = 4.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        item {
            Text("Effects on ${layer.label} (${layer.effectIds.size})", color = W1, fontSize = 12.sp, fontWeight = FontWeight.Bold)
        }
        items(layer.effectIds) { fxId ->
            Column(Modifier.fillMaxWidth().background(A3, RoundedCornerShape(4.dp)).padding(6.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(fxId.substringAfterLast('.'), color = Y1, fontSize = 11.sp, fontWeight = FontWeight.Bold, modifier = Modifier.weight(1f))
                    TextButton(onClick = { vm.removeEffect(fxId) }, contentPadding = PaddingValues(horizontal = 6.dp), modifier = Modifier.height(24.dp)) {
                        Text(stringResource(R.string.remove), color = Color(0xFFF16586), fontSize = 10.sp)
                    }
                }
                val params = catalog[fxId] ?: emptyList()
                if (params.isEmpty()) {
                    Text("No editable parameters in the catalogue for this effect.", color = I2, fontSize = 9.sp)
                }
                params.take(8).forEach { (pid, default, _) ->
                    val key = "$fxId|$pid"
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp), modifier = Modifier.padding(top = 2.dp)) {
                        Text(pid, color = D2, fontSize = 9.sp, modifier = Modifier.width(72.dp), maxLines = 1, overflow = TextOverflow.Ellipsis)
                        BasicTextField(
                            value = paramValues[key] ?: default,
                            onValueChange = { paramValues = HashMap(paramValues).apply { put(key, it) } },
                            textStyle = TextStyle(color = W1, fontSize = 11.sp),
                            singleLine = true,
                            modifier = Modifier.weight(1f).height(24.dp).background(A9, RoundedCornerShape(3.dp)),
                            decorationBox = { inner -> Box(Modifier.fillMaxSize().padding(horizontal = 5.dp), contentAlignment = Alignment.CenterStart) { inner() } },
                        )
                        TextButton(onClick = { vm.setEffectParam(fxId, pid, paramValues[key] ?: default) }, contentPadding = PaddingValues(horizontal = 4.dp), modifier = Modifier.height(24.dp)) { Text(stringResource(R.string.apply), color = Y1, fontSize = 9.sp) }
                        TextButton(onClick = { vm.addKeyframe("effect", pid, paramValues[key] ?: default, effectId = fxId) }, contentPadding = PaddingValues(horizontal = 4.dp), modifier = Modifier.height(24.dp)) { Text("KF", color = KEYFRAME, fontSize = 9.sp) }
                    }
                }
            }
        }
        item {
            Text(stringResource(R.string.add_effect), color = W1, fontSize = 12.sp, fontWeight = FontWeight.Bold, modifier = Modifier.padding(top = 2.dp))
            BasicTextField(
                value = filter,
                onValueChange = { filter = it },
                textStyle = TextStyle(color = W1, fontSize = 11.sp),
                singleLine = true,
                modifier = Modifier.fillMaxWidth().height(26.dp).background(A3, RoundedCornerShape(3.dp)),
                decorationBox = { inner ->
                    Box(Modifier.fillMaxSize().padding(horizontal = 6.dp), contentAlignment = Alignment.CenterStart) {
                        if (filter.isEmpty()) Text("Search ${allIds.size} effects, e.g. blur, color, shake", color = I2, fontSize = 11.sp)
                        inner()
                    }
                },
            )
        }
        val matches = allIds.filter { it.contains(filter.trim(), ignoreCase = true) && it !in layer.effectIds }.take(40)
        items(matches) { fxId ->
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(fxId, color = Color(0xFFC6CBD6), fontSize = 10.sp, modifier = Modifier.weight(1f))
                TextButton(onClick = { vm.addEffect(fxId) }, contentPadding = PaddingValues(horizontal = 6.dp), modifier = Modifier.height(24.dp)) {
                    Text(stringResource(R.string.gs_add_title), color = Y1, fontSize = 10.sp, fontWeight = FontWeight.Bold)
                }
            }
        }
    }
}

private val GRAPH_PARAMS = listOf("location", "scale", "rotation", "opacity")

private fun gy(y: Float, h: Float): Float = h * (1f - (y + 0.5f) / 2f)

private fun invGy(py: Float, h: Float): Float = (1f - py / h) * 2f - 0.5f

private fun parseCubicBezier(easing: String): FloatArray? {
    val parts = easing.trim().split(Regex("\\s+"))
    if (parts.size != 5 || (parts[0] != "cubicBezier" && parts[0] != "cubic-bezier")) return null
    val nums = FloatArray(4)
    for (i in 0 until 4) nums[i] = parts[i + 1].toFloatOrNull() ?: return null
    return nums
}

@Composable
private fun GraphTab(vm: EditorViewModel, state: EditorUiState) {
    val layer = state.summary?.layers?.find { it.id == state.selectedId }
    if (layer == null) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text("Select a layer to edit its easing curves.", color = I2, fontSize = 12.sp)
        }
        return
    }
    var param by remember(layer.id) { mutableStateOf("location") }
    val keyframes = remember(state.xml, layer.id, param) { vm.trackKeyframes(param) }
    var selectedKf by remember(state.xml, layer.id, param) { mutableStateOf(0) }

    Column(Modifier.fillMaxSize().padding(6.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            GRAPH_PARAMS.forEach { p ->
                if (p == param) Button(onClick = { param = p }, contentPadding = PaddingValues(horizontal = 6.dp, vertical = 2.dp), modifier = Modifier.height(26.dp)) { Text(p, fontSize = 10.sp) }
                else OutlinedButton(onClick = { param = p }, contentPadding = PaddingValues(horizontal = 6.dp, vertical = 2.dp), modifier = Modifier.height(26.dp)) { Text(p, color = D2, fontSize = 10.sp) }
            }
        }
        if (keyframes.isEmpty()) {
            Text(
                "No keyframes on ${layer.label} · $param. Add keyframes in Transform, then return here to edit the curve.",
                color = I2,
                fontSize = 10.sp,
            )
            return@Column
        }
        val safeKf = selectedKf.coerceIn(0, keyframes.size - 1)
        val kf = keyframes[safeKf]
        val parsed = parseCubicBezier(kf.easing)
        val kfKey = "${layer.id}|$param|${kf.t}|${kf.easing}"
        var x1 by remember(kfKey) { mutableStateOf(parsed?.get(0) ?: 0.42f) }
        var y1 by remember(kfKey) { mutableStateOf(parsed?.get(1) ?: 0.0f) }
        var x2 by remember(kfKey) { mutableStateOf(parsed?.get(2) ?: 0.58f) }
        var y2 by remember(kfKey) { mutableStateOf(parsed?.get(3) ?: 1.0f) }
        Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            keyframes.forEachIndexed { i, k ->
                val label = "t=${"%.2f".format(k.t)}"
                if (i == safeKf) Button(onClick = { selectedKf = i }, contentPadding = PaddingValues(horizontal = 5.dp, vertical = 2.dp), modifier = Modifier.height(24.dp)) { Text(label, fontSize = 9.sp) }
                else OutlinedButton(onClick = { selectedKf = i }, contentPadding = PaddingValues(horizontal = 5.dp, vertical = 2.dp), modifier = Modifier.height(24.dp)) { Text(label, color = D2, fontSize = 9.sp) }
            }
        }
        Canvas(
            Modifier
                .fillMaxWidth()
                .height(92.dp)
                .background(A11, RoundedCornerShape(3.dp))
                .pointerInput(kfKey) {
                    var active = 1
                    detectDragGestures(
                        onDragStart = { off ->
                            val w = size.width.toFloat()
                            val h = size.height.toFloat()
                            val p1 = Offset(x1 * w, gy(y1, h))
                            val p2 = Offset(x2 * w, gy(y2, h))
                            active = if ((off - p1).getDistance() <= (off - p2).getDistance()) 1 else 2
                        },
                        onDrag = { change, _ ->
                            val w = size.width.toFloat()
                            val h = size.height.toFloat()
                            val nx = (change.position.x / w).coerceIn(0f, 1f)
                            val ny = invGy(change.position.y, h).coerceIn(-0.5f, 1.5f)
                            if (active == 1) {
                                x1 = nx
                                y1 = ny
                            } else {
                                x2 = nx
                                y2 = ny
                            }
                            change.consume()
                        },
                    )
                },
        ) {
            val w = size.width
            val h = size.height
            for (i in 0..4) {
                drawLine(A7, Offset(w * i / 4f, 0f), Offset(w * i / 4f, h), strokeWidth = 1f)
                drawLine(A7, Offset(0f, h * i / 4f), Offset(w, h * i / 4f), strokeWidth = 1f)
            }
            drawLine(Color(0xFF55607A), Offset(0f, gy(0f, h)), Offset(w, gy(1f, h)), strokeWidth = 1.5f)
            val p1 = Offset(x1 * w, gy(y1, h))
            val p2 = Offset(x2 * w, gy(y2, h))
            drawLine(E1, Offset(0f, gy(0f, h)), p1, strokeWidth = 1.5f)
            drawLine(KEYFRAME, Offset(w, gy(1f, h)), p2, strokeWidth = 1.5f)
            var prev = Offset(0f, gy(0f, h))
            for (i in 1..64) {
                val s = i / 64f
                val u = 1f - s
                val bx = 3f * u * u * s * x1 + 3f * u * s * s * x2 + s * s * s
                val by = 3f * u * u * s * y1 + 3f * u * s * s * y2 + s * s * s
                val cur = Offset(bx * w, gy(by, h))
                drawLine(W1, prev, cur, strokeWidth = 2f)
                prev = cur
            }
            drawCircle(E1, radius = 7f, center = p1)
            drawCircle(KEYFRAME, radius = 7f, center = p2)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(4.dp), verticalAlignment = Alignment.CenterVertically) {
            OutlinedButton(onClick = { x1 = 0f; y1 = 0f; x2 = 1f; y2 = 1f }, contentPadding = PaddingValues(horizontal = 6.dp, vertical = 2.dp), modifier = Modifier.height(24.dp)) { Text("Linear", color = D2, fontSize = 9.sp) }
            OutlinedButton(onClick = { x1 = 0.25f; y1 = 0.1f; x2 = 0.25f; y2 = 1f }, contentPadding = PaddingValues(horizontal = 6.dp, vertical = 2.dp), modifier = Modifier.height(24.dp)) { Text("Ease", color = D2, fontSize = 9.sp) }
            OutlinedButton(onClick = { x1 = 0.42f; y1 = 0f; x2 = 0.58f; y2 = 1f }, contentPadding = PaddingValues(horizontal = 6.dp, vertical = 2.dp), modifier = Modifier.height(24.dp)) { Text("Ease in-out", color = D2, fontSize = 9.sp) }
            Button(
                onClick = {
                    vm.setKeyframeEasing(
                        kf.t,
                        param,
                        "cubicBezier ${"%.4f".format(x1)} ${"%.4f".format(y1)} ${"%.4f".format(x2)} ${"%.4f".format(y2)}",
                    )
                },
                contentPadding = PaddingValues(horizontal = 8.dp, vertical = 2.dp),
                modifier = Modifier.height(24.dp),
                colors = ButtonDefaults.buttonColors(containerColor = E1, contentColor = Color(0xFF0C0D13)),
            ) { Text(stringResource(R.string.apply), fontSize = 9.sp) }
        }
    }
}
