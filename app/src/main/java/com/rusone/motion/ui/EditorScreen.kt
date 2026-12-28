package com.rusone.motion.ui

import android.graphics.BitmapFactory
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Tab
import androidx.compose.material3.TabRow
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.rusone.motion.EditorUiState
import com.rusone.motion.EditorViewModel
import com.rusone.motion.engine.LayerInfo
import com.rusone.motion.engine.RustEngine
import org.json.JSONArray
import java.io.File

private val ACCENT = Color(0xFF35C6F4)
private val KEYFRAME = Color(0xFFE07A3C)

@Composable
fun EditorScreen(vm: EditorViewModel, state: EditorUiState, onBack: () -> Unit) {
    var tab by remember { mutableStateOf(0) }
    val summary = state.summary

    Column(Modifier.fillMaxSize()) {
        // ---- top bar
        Row(
            Modifier.fillMaxWidth().background(MaterialTheme.colorScheme.surface).padding(8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            TextButton(onClick = onBack) { Text("Back") }
            Text(
                text = (summary?.title ?: "Editor") + if (state.dirty) " *" else "",
                style = MaterialTheme.typography.titleSmall,
                modifier = Modifier.weight(1f),
            )
            TextButton(onClick = { vm.undo() }, enabled = state.undoDepth > 0) { Text("Undo") }
            TextButton(onClick = { vm.redo() }, enabled = state.redoDepth > 0) { Text("Redo") }
            Button(onClick = { vm.save() }, enabled = state.xml.isNotBlank()) { Text("Save") }
        }

        // ---- preview
        PreviewArea(state, Modifier.weight(1f).fillMaxWidth())

        // ---- transport + timeline
        if (summary != null) {
            Row(
                Modifier.fillMaxWidth().padding(horizontal = 12.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                OutlinedButton(onClick = { vm.togglePlay() }) { Text(if (state.playing) "Pause" else "Play") }
                Text("${state.timeMs.toInt()} / ${summary.totalTime.toInt()} ms", style = MaterialTheme.typography.labelMedium)
                Text(
                    "${summary.width}x${summary.height} @${summary.fps}fps",
                    style = MaterialTheme.typography.labelSmall,
                    modifier = Modifier.weight(1f),
                )
                OutlinedButton(onClick = { vm.exportPng(File(vm.getApplication<android.app.Application>().getExternalFilesDir(null) ?: vm.getApplication<android.app.Application>().filesDir, "exports")) }) {
                    Text("Export PNG")
                }
                OutlinedButton(onClick = {
                    val dir = File(vm.getApplication<android.app.Application>().getExternalFilesDir(null) ?: vm.getApplication<android.app.Application>().filesDir, "exports")
                    vm.exportGif(dir, summary.fps.toFloatOrNull() ?: 30f)
                }) {
                    Text("Export GIF")
                }
                OutlinedButton(enabled = !state.busy, onClick = {
                    val dir = File(vm.getApplication<android.app.Application>().getExternalFilesDir(null) ?: vm.getApplication<android.app.Application>().filesDir, "exports")
                    vm.exportMp4(dir, summary.fps.toFloatOrNull() ?: 30f)
                }) {
                    Text(if (state.busy) "Exporting…" else "Export MP4")
                }
            }
            Timeline(vm, state, Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 4.dp))
        }

        // ---- messages
        (state.error ?: state.message)?.let { msg ->
            Row(Modifier.fillMaxWidth().padding(horizontal = 12.dp), verticalAlignment = Alignment.CenterVertically) {
                Text(
                    msg,
                    color = if (state.error != null) MaterialTheme.colorScheme.error else Color(0xFF3EE08A),
                    style = MaterialTheme.typography.labelSmall,
                    modifier = Modifier.weight(1f),
                )
                TextButton(onClick = { vm.clearMessage() }) { Text("Dismiss") }
            }
        }
        if (state.report.isNotBlank()) {
            Text(
                state.report,
                style = MaterialTheme.typography.labelSmall,
                maxLines = 2,
                modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp),
            )
        }

        HorizontalDivider()
        TabRow(selectedTabIndex = tab) {
            Tab(selected = tab == 0, onClick = { tab = 0 }, text = { Text("Layers") })
            Tab(selected = tab == 1, onClick = { tab = 1 }, text = { Text("Inspector") })
            Tab(selected = tab == 2, onClick = { tab = 2 }, text = { Text("Effects") })
            Tab(selected = tab == 3, onClick = { tab = 3 }, text = { Text("Graph") })
        }
        Box(Modifier.fillMaxWidth().weight(0.9f)) {
            when (tab) {
                0 -> LayersTab(vm, state)
                1 -> InspectorTab(vm, state)
                2 -> EffectsTab(vm, state)
                else -> GraphTab(vm, state)
            }
        }
    }
}

@Composable
private fun PreviewArea(state: EditorUiState, modifier: Modifier) {
    val png = state.framePng
    val bitmap = remember(png) {
        png?.let { runCatching { BitmapFactory.decodeByteArray(it, 0, it.size)?.asImageBitmap() }.getOrNull() }
    }
    // Canvas view transform: pinch to zoom (0.5x..8x) and drag to pan.
    var zoom by remember { mutableStateOf(1f) }
    var pan by remember { mutableStateOf(Offset.Zero) }
    Box(
        modifier
            .background(Color.Black)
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
                contentDescription = "Rendered preview frame",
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
            Text(
                "${(zoom * 100).toInt()}%",
                color = Color(0xAAFFFFFF),
                style = MaterialTheme.typography.labelSmall,
                modifier = Modifier.align(Alignment.BottomStart).padding(4.dp),
            )
        } else {
            Text("Preview renders here", color = Color(0xFF6B7590))
        }
    }
}

@Composable
private fun Timeline(vm: EditorViewModel, state: EditorUiState, modifier: Modifier) {
    val summary = state.summary ?: return
    val layers = summary.layers
    val total = summary.totalTime.coerceAtLeast(1f)
    val heightDp = (32 + layers.size * 22).coerceIn(90, 260).dp
    val selectedId = state.selectedId
    val timeMs = state.timeMs

    Canvas(
        modifier
            .height(heightDp)
            .background(Color(0xFF151A26))
            .pointerInput(total) {
                detectTapGestures { off -> vm.setTime(off.x / size.width * total) }
            }
            .pointerInput(layers, total, selectedId) {
                var mode = 0 // 0 = scrub, 1 = drag keyframe, 2 = resize start, 3 = resize end
                var dragLayerId = -1L
                var dragSpan = 1f
                var kfFrom = 0f
                var startT = 0f
                var endT = 0f
                val rowH = 22f
                detectDragGestures(
                    onDragStart = { off ->
                        val w = size.width.toFloat().coerceAtLeast(1f)
                        val rowIndex = (off.y / rowH).toInt()
                        mode = 0
                        // Near a keyframe marker?
                        val layer = layers.getOrNull(rowIndex)
                        if (layer != null && off.y >= rowIndex * rowH + 4f) {
                            val span = (layer.endTime - layer.startTime).coerceAtLeast(1f)
                            var best = Float.MAX_VALUE
                            var bestT: Float? = null
                            layer.kfTimes.forEach { t ->
                                val cx = (layer.startTime + t * span) / total * w
                                val d = kotlin.math.abs(off.x - cx)
                                if (d < 14f && d < best) {
                                    best = d
                                    bestT = t
                                }
                            }
                            if (bestT != null) {
                                mode = 1
                                dragLayerId = layer.id
                                dragSpan = span
                                kfFrom = bestT!!
                            }
                        }
                        // Near an edge of the selected layer bar?
                        if (mode == 0 && selectedId != null) {
                            val selIdx = layers.indexOfFirst { it.id == selectedId }
                            val sel = layers.getOrNull(selIdx)
                            if (sel != null && rowIndex == selIdx) {
                                val x0 = sel.startTime / total * w
                                val x1 = sel.endTime / total * w
                                startT = sel.startTime
                                endT = sel.endTime
                                dragLayerId = sel.id
                                if (kotlin.math.abs(off.x - x0) <= 12f) mode = 2
                                else if (kotlin.math.abs(off.x - x1) <= 12f) mode = 3
                            }
                        }
                        if (mode == 0) vm.setTime((off.x / w * total).coerceIn(0f, total))
                    },
                    onDrag = { change, _ ->
                        val w = size.width.toFloat().coerceAtLeast(1f)
                        val t = (change.position.x / w * total).coerceIn(0f, total)
                        when (mode) {
                            1 -> {
                                val layer = layers.find { it.id == dragLayerId }
                                val base = layer?.startTime ?: 0f
                                val nt = ((t - base) / dragSpan).coerceIn(0f, 1f)
                                if (kotlin.math.abs(nt - kfFrom) > 0.004f) {
                                    vm.moveLayerKeyframe(dragLayerId, kfFrom, nt)
                                    kfFrom = nt
                                }
                            }
                            2 -> if (t > 1f && t < endT - 10f) vm.setLayerTiming(dragLayerId, t, endT)
                            3 -> if (t < total && t > startT + 10f) vm.setLayerTiming(dragLayerId, startT, t)
                            else -> vm.setTime(t)
                        }
                        change.consume()
                    },
                    onDragEnd = { mode = 0 },
                    onDragCancel = { mode = 0 },
                )
            }
    ) {
        val w = size.width
        val rowH = 22f
        // Layer rows
        layers.forEachIndexed { i, layer ->
            val y = i * rowH + 4f
            val x0 = layer.startTime / total * w
            val x1 = layer.endTime / total * w
            drawRect(
                color = if (layer.id == selectedId) ACCENT.copy(alpha = 0.85f) else Color(0xFF2C3550),
                topLeft = Offset(x0, y),
                size = Size((x1 - x0).coerceAtLeast(2f), rowH - 6f),
            )
            val span = layer.endTime - layer.startTime
            layer.kfTimes.forEach { t ->
                val cx = (layer.startTime + t * span) / total * w
                val cy = y + (rowH - 6f) / 2f
                drawRect(
                    color = KEYFRAME,
                    topLeft = Offset(cx - 3f, cy - 3f),
                    size = Size(6f, 6f),
                )
            }
            if (layer.hidden) {
                drawRect(Color(0x88000000), topLeft = Offset(x0, y), size = Size((x1 - x0).coerceAtLeast(2f), rowH - 6f))
            }
        }
        // Playhead
        val px = timeMs / total * w
        drawLine(Color.White, Offset(px, 0f), Offset(px, size.height), strokeWidth = 2f)
    }
}

@Composable
private fun LayersTab(vm: EditorViewModel, state: EditorUiState) {
    val layers = state.summary?.layers ?: emptyList()
    val selected = layers.find { it.id == state.selectedId }
    Column(Modifier.fillMaxSize().padding(8.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            listOf(
                "Rect" to ".rect",
                "Circle" to ".circle",
                "Star" to ".star",
                "Triangle" to ".triangle",
                "Plus" to ".plus",
            ).forEach { (label, tpl) ->
                OutlinedButton(onClick = { vm.addShape(tpl) }) { Text(label) }
            }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(6.dp), modifier = Modifier.padding(top = 4.dp)) {
            OutlinedButton(onClick = { vm.addText("Text") }) { Text("Text") }
            OutlinedButton(onClick = { vm.addNull() }) { Text("Null") }
            if (selected != null) {
                OutlinedButton(onClick = { vm.reorderSelected(-1) }) { Text("Down") }
                OutlinedButton(onClick = { vm.reorderSelected(+1) }) { Text("Up") }
                OutlinedButton(onClick = { vm.deleteSelected() }) { Text("Delete") }
            }
        }
        LazyColumn(Modifier.fillMaxSize().padding(top = 6.dp)) {
            // Top-most layer first, matching how layers stack on the canvas.
            items(layers.reversed()) { layer ->
                LayerRow(vm, layer, layer.id == state.selectedId)
            }
        }
    }
}

@Composable
private fun LayerRow(vm: EditorViewModel, layer: LayerInfo, selected: Boolean) {
    Row(
        Modifier
            .fillMaxWidth()
            .background(if (selected) MaterialTheme.colorScheme.surfaceVariant else Color.Transparent)
            .padding(horizontal = 8.dp, vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp)
    ) {
        TextButton(onClick = { vm.select(layer.id) }, modifier = Modifier.weight(1f)) {
            Text(
                text = "${layer.label}  [${layer.tag}]",
                fontWeight = if (selected) FontWeight.Bold else FontWeight.Normal,
            )
        }
        Text("${layer.startTime.toInt()}..${layer.endTime.toInt()}ms", style = MaterialTheme.typography.labelSmall)
        if (layer.effects > 0) Text("fx:${layer.effects}", style = MaterialTheme.typography.labelSmall)
        if (layer.animated) Text("kf", color = KEYFRAME, style = MaterialTheme.typography.labelSmall)
    }
}

@Composable
private fun InspectorTab(vm: EditorViewModel, state: EditorUiState) {
    val summary = state.summary
    val layer = summary?.layers?.find { it.id == state.selectedId }
    if (summary == null || layer == null) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text("Select a layer to edit its properties", color = Color(0xFF8A93A8))
        }
        return
    }
    var name by remember(layer.id) { mutableStateOf(layer.label) }
    var startText by remember(layer.id) { mutableStateOf(layer.startTime.toInt().toString()) }
    var endText by remember(layer.id) { mutableStateOf(layer.endTime.toInt().toString()) }

    LazyColumn(Modifier.fillMaxSize().padding(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        item {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                OutlinedTextField(value = name, onValueChange = { name = it }, label = { Text("Layer name") }, singleLine = true, modifier = Modifier.weight(1f))
                OutlinedButton(onClick = { vm.renameSelected(name) }) { Text("Rename") }
            }
        }
        item {
            Column {
                Text("Parent: ${summary.layers.find { it.id == layer.parent }?.label ?: "none"}", style = MaterialTheme.typography.labelMedium)
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    OutlinedButton(onClick = { vm.setParent(null) }) { Text("No parent") }
                    summary.layers.filter { it.id != layer.id }.take(6).forEach { p ->
                        OutlinedButton(onClick = { vm.setParent(p.id) }) { Text(p.label) }
                    }
                }
            }
        }
        if (layer.shapeParams.isNotEmpty()) {
            item {
                Column {
                    Text("Shape params (${layer.template})", style = MaterialTheme.typography.labelMedium)
                    layer.shapeParams.forEach { sp ->
                        val fv = sp.value.toFloatOrNull()
                        if (sp.type == "float" && fv != null) {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Text("${sp.name} ${"%.1f".format(fv)}", style = MaterialTheme.typography.labelSmall)
                                Slider(
                                    value = fv,
                                    onValueChange = { vm.setShapeParam(sp.name, it.toString()) },
                                    valueRange = shapeParamRange(sp.name),
                                    modifier = Modifier.weight(1f),
                                )
                            }
                        } else {
                            Text("${sp.name} = ${sp.value}", style = MaterialTheme.typography.labelSmall)
                        }
                    }
                }
            }
        }
        item {
            Text("Position", style = MaterialTheme.typography.labelMedium)
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("X ${layer.location.getOrElse(0) { 0f }.toInt()}", style = MaterialTheme.typography.labelSmall)
                Slider(
                    value = layer.location.getOrElse(0) { 0f },
                    onValueChange = { vm.setLocation(it, layer.location.getOrElse(1) { 0f }) },
                    valueRange = -200f..(summary.width + 200f),
                    modifier = Modifier.weight(1f),
                )
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Y ${layer.location.getOrElse(1) { 0f }.toInt()}", style = MaterialTheme.typography.labelSmall)
                Slider(
                    value = layer.location.getOrElse(1) { 0f },
                    onValueChange = { vm.setLocation(layer.location.getOrElse(0) { 0f }, it) },
                    valueRange = -200f..(summary.height + 200f),
                    modifier = Modifier.weight(1f),
                )
            }
        }
        item {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Opacity ${"%.2f".format(layer.opacity)}", style = MaterialTheme.typography.labelSmall)
                Slider(
                    value = layer.opacity.coerceIn(0f, 1f),
                    onValueChange = { vm.setOpacity(it) },
                    valueRange = 0f..1f,
                    modifier = Modifier.weight(1f),
                )
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Scale ${"%.2f".format(layer.scale.getOrElse(0) { 1f })}", style = MaterialTheme.typography.labelSmall)
                Slider(
                    value = layer.scale.getOrElse(0) { 1f }.coerceIn(0.05f, 6f),
                    onValueChange = { vm.setScale(it) },
                    valueRange = 0.05f..6f,
                    modifier = Modifier.weight(1f),
                )
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Rotation ${layer.rotation.toInt()}°", style = MaterialTheme.typography.labelSmall)
                Slider(
                    value = layer.rotation.coerceIn(-360f, 360f),
                    onValueChange = { vm.setRotation(it) },
                    valueRange = -360f..360f,
                    modifier = Modifier.weight(1f),
                )
            }
        }
        item {
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                OutlinedButton(onClick = {
                    vm.addKeyframe("transform", "location", "${layer.location.getOrElse(0) { 0f }},${layer.location.getOrElse(1) { 0f }},${layer.location.getOrElse(2) { 0f }}")
                }) { Text("KF position") }
                OutlinedButton(onClick = {
                    vm.addKeyframe("transform", "opacity", layer.opacity.toString())
                }) { Text("KF opacity") }
                OutlinedButton(onClick = { vm.removeKeyframeAtPlayhead() }) { Text("Del KF") }
            }
            Text(
                "Keyframe = playhead time mapped into the layer window (${vm.keyframeTime()?.let { "%.3f".format(it) } ?: "-"}). New keyframes use ease-in-out.",
                style = MaterialTheme.typography.labelSmall,
            )
        }
        item {
            Text("Timing", style = MaterialTheme.typography.labelMedium)
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                OutlinedTextField(value = startText, onValueChange = { startText = it.filter(Char::isDigit) }, label = { Text("Start ms") }, singleLine = true, modifier = Modifier.weight(1f))
                OutlinedTextField(value = endText, onValueChange = { endText = it.filter(Char::isDigit) }, label = { Text("End ms") }, singleLine = true, modifier = Modifier.weight(1f))
                OutlinedButton(onClick = {
                    val a = startText.toIntOrNull()
                    val b = endText.toIntOrNull()
                    if (a != null && b != null) vm.setTiming(a.toFloat(), b.toFloat())
                }) { Text("Apply") }
            }
        }
        item {
            var speedText by remember(layer.id) { mutableStateOf("1.0") }
            Text("Playback speed", style = MaterialTheme.typography.labelMedium)
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                OutlinedTextField(value = speedText, onValueChange = { speedText = it }, label = { Text("Speed") }, singleLine = true, modifier = Modifier.weight(1f))
                OutlinedButton(onClick = { speedText.toFloatOrNull()?.let { vm.setSpeed(it) } }) { Text("Apply") }
            }
        }
        item {
            Text("Blend mode: ${layer.blending}", style = MaterialTheme.typography.labelMedium)
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                listOf("normal", "screen", "multiply", "overlay", "lighten", "darken").forEach { mode ->
                    OutlinedButton(onClick = { vm.setBlending(mode) }) { Text(mode) }
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp), modifier = Modifier.padding(top = 4.dp)) {
                listOf("mask", "clipping-mask", "exclude", "difference", "hardlight", "softlight").forEach { mode ->
                    OutlinedButton(onClick = { vm.setBlending(mode) }) { Text(mode) }
                }
            }
        }
        item {
            Text("Clipping mask", style = MaterialTheme.typography.labelMedium)
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                OutlinedButton(onClick = { vm.setClippingMask(true) }) { Text("Set as clipping mask") }
                OutlinedButton(onClick = { vm.setClippingMask(false) }) { Text("Clear clipping mask") }
            }
            Text(
                "A clipping mask layer is not drawn; its shape clips everything below it in the layer order.",
                style = MaterialTheme.typography.labelSmall,
            )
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
            Text("Select a layer to edit its easing curves", color = Color(0xFF8A93A8))
        }
        return
    }
    var param by remember(layer.id) { mutableStateOf("location") }
    val keyframes = remember(state.xml, layer.id, param) { vm.trackKeyframes(param) }
    var selectedKf by remember(state.xml, layer.id, param) { mutableStateOf(0) }

    Column(Modifier.fillMaxSize().padding(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            GRAPH_PARAMS.forEach { p ->
                if (p == param) Button(onClick = { param = p }) { Text(p) }
                else OutlinedButton(onClick = { param = p }) { Text(p) }
            }
        }
        if (keyframes.isEmpty()) {
            Text(
                "No keyframes on ${layer.label} · $param. Add keyframes in the Inspector (KF position / KF opacity), then return here to edit the curve.",
                style = MaterialTheme.typography.labelSmall,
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
        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            keyframes.forEachIndexed { i, k ->
                val label = "t=${"%.2f".format(k.t)}"
                if (i == safeKf) Button(onClick = { selectedKf = i }) { Text(label) }
                else OutlinedButton(onClick = { selectedKf = i }) { Text(label) }
            }
        }
        Text(
            "Keyframe t=${"%.3f".format(kf.t)} value=${kf.value} · easing: ${kf.easing}",
            style = MaterialTheme.typography.labelSmall,
        )
        Canvas(
            Modifier
                .fillMaxWidth()
                .height(200.dp)
                .background(Color(0xFF151A26))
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
                drawLine(Color(0xFF2C3550), Offset(w * i / 4f, 0f), Offset(w * i / 4f, h), strokeWidth = 1f)
                drawLine(Color(0xFF2C3550), Offset(0f, h * i / 4f), Offset(w, h * i / 4f), strokeWidth = 1f)
            }
            drawLine(Color(0xFF55607A), Offset(0f, gy(0f, h)), Offset(w, gy(1f, h)), strokeWidth = 1.5f)
            val p1 = Offset(x1 * w, gy(y1, h))
            val p2 = Offset(x2 * w, gy(y2, h))
            drawLine(ACCENT, Offset(0f, gy(0f, h)), p1, strokeWidth = 1.5f)
            drawLine(KEYFRAME, Offset(w, gy(1f, h)), p2, strokeWidth = 1.5f)
            var prev = Offset(0f, gy(0f, h))
            for (i in 1..64) {
                val s = i / 64f
                val u = 1f - s
                val bx = 3f * u * u * s * x1 + 3f * u * s * s * x2 + s * s * s
                val by = 3f * u * u * s * y1 + 3f * u * s * s * y2 + s * s * s
                val cur = Offset(bx * w, gy(by, h))
                drawLine(Color.White, prev, cur, strokeWidth = 2.5f)
                prev = cur
            }
            drawCircle(ACCENT, radius = 8f, center = p1)
            drawCircle(KEYFRAME, radius = 8f, center = p2)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            OutlinedButton(onClick = { x1 = 0f; y1 = 0f; x2 = 1f; y2 = 1f }) { Text("Linear") }
            OutlinedButton(onClick = { x1 = 0.25f; y1 = 0.1f; x2 = 0.25f; y2 = 1f }) { Text("Ease") }
            OutlinedButton(onClick = { x1 = 0.42f; y1 = 0f; x2 = 0.58f; y2 = 1f }) { Text("Ease in-out") }
        }
        Button(onClick = {
            vm.setKeyframeEasing(
                kf.t,
                param,
                "cubicBezier ${"%.4f".format(x1)} ${"%.4f".format(y1)} ${"%.4f".format(x2)} ${"%.4f".format(y2)}",
            )
        }) { Text("Apply curve to keyframe") }
        Text(
            "Drag the two handles to edit the cubic Bezier curve, then apply. The preview and timeline update from the engine interpolation.",
            style = MaterialTheme.typography.labelSmall,
        )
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
            Text("Select a layer to add effects", color = Color(0xFF8A93A8))
        }
        return
    }

    LazyColumn(Modifier.fillMaxSize().padding(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        item {
            Text("Effects on ${layer.label} (${layer.effectIds.size})", style = MaterialTheme.typography.titleSmall)
        }
        items(layer.effectIds) { fxId ->
            Column(Modifier.fillMaxWidth().background(MaterialTheme.colorScheme.surface).padding(8.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(fxId.substringAfterLast('.'), style = MaterialTheme.typography.labelLarge, modifier = Modifier.weight(1f))
                    OutlinedButton(onClick = { vm.removeEffect(fxId) }) { Text("Remove") }
                }
                val params = catalog[fxId] ?: emptyList()
                if (params.isEmpty()) {
                    Text("This effect has no numeric parameters in the catalogue.", style = MaterialTheme.typography.labelSmall)
                }
                params.take(6).forEach { (pid, default, _) ->
                    val key = "$fxId|$pid"
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        OutlinedTextField(
                            value = paramValues[key] ?: default,
                            onValueChange = { paramValues = HashMap(paramValues).apply { put(key, it) } },
                            label = { Text(pid) },
                            singleLine = true,
                            modifier = Modifier.weight(1f),
                        )
                        OutlinedButton(onClick = {
                            vm.setEffectParam(fxId, pid, paramValues[key] ?: default)
                        }) { Text("Set") }
                        OutlinedButton(onClick = {
                            vm.addKeyframe("effect", pid, paramValues[key] ?: default, effectId = fxId)
                        }) { Text("KF") }
                    }
                }
            }
        }
        item {
            Text("Add effect", style = MaterialTheme.typography.titleSmall)
            OutlinedTextField(
                value = filter,
                onValueChange = { filter = it },
                label = { Text("Search ${allIds.size} effects, e.g. blur, color, shake") },
                singleLine = true,
                modifier = Modifier.fillMaxWidth(),
            )
        }
        val matches = allIds.filter { it.contains(filter.trim(), ignoreCase = true) && it !in layer.effectIds }.take(40)
        items(matches) { fxId ->
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(fxId, style = MaterialTheme.typography.labelSmall, modifier = Modifier.weight(1f))
                OutlinedButton(onClick = { vm.addEffect(fxId) }) { Text("Add") }
            }
        }
    }
}
