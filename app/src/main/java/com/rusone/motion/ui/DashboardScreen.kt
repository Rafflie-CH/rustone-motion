package com.rusone.motion.ui

import android.graphics.BitmapFactory
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.rusone.motion.EditorViewModel
import com.rusone.motion.R
import com.rusone.motion.engine.ProjectStore
import com.rusone.motion.engine.RustEngine
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import kotlin.math.max
import kotlin.math.roundToInt

// Colours from the reference resources (res/values/colors.xml).
private val A10 = Color(0xFF191B27)
private val A9 = Color(0xFF202332)
private val A2 = Color(0xFF1E2239)
private val A3 = Color(0xFF242636)
private val G3 = Color(0xFFD8D8D8)
private val G1 = Color(0xFFEAEAEC)
private val Y1 = Color(0xFF00FFA8)
private val E1 = Color(0xFF29E59C)
private val D2 = Color(0xFF979797)
private val I2 = Color(0xFF828A93)

@Composable
fun DashboardScreen(vm: EditorViewModel, onOpened: () -> Unit) {
    val state by vm.state.collectAsState()
    var projects by remember { mutableStateOf(vm.store.list()) }
    var showCreate by remember { mutableStateOf(false) }
    var renameTarget by remember { mutableStateOf<ProjectStore.ProjectEntry?>(null) }
    var localError by remember { mutableStateOf<String?>(null) }

    Column(
        Modifier
            .fillMaxSize()
            .background(A10)
            .statusBarsPadding()
    ) {
        // Top bar (reference: home top bar with app logo, tabs Home / Projects / My Elements).
        Column(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 14.dp, bottom = 8.dp)) {
            Text(stringResource(R.string.app_name), color = Color.White, fontSize = 22.sp, fontWeight = FontWeight.Bold)
            Text(stringResource(R.string.app_slogan), color = I2, fontSize = 12.sp, modifier = Modifier.padding(top = 2.dp))
            Row(
                Modifier.fillMaxWidth().padding(top = 14.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    stringResource(R.string.activity_project_list) + " (${projects.size})",
                    color = Color.White,
                    fontSize = 16.sp,
                    fontWeight = FontWeight.Bold,
                    modifier = Modifier.weight(1f),
                )
                Button(
                    onClick = { localError = null; showCreate = true },
                    colors = ButtonDefaults.buttonColors(containerColor = E1, contentColor = Color(0xFF0C0D13)),
                ) { Text(stringResource(R.string.new_project)) }
            }
        }
        HorizontalDivider(thickness = 0.5.dp, color = Color(0xFF2C3046))

        (localError ?: state.error)?.let {
            Text(it, color = MaterialTheme.colorScheme.error, fontSize = 12.sp, modifier = Modifier.padding(horizontal = 16.dp, vertical = 6.dp))
        }

        if (projects.isEmpty()) {
            Column(
                Modifier.fillMaxSize().padding(32.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.Center,
            ) {
                Text(stringResource(R.string.project_list_empty_state_title), color = Color.White, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Text(stringResource(R.string.project_list_empty_state_first_row), color = D2, fontSize = 13.sp, modifier = Modifier.padding(top = 6.dp))
                Text(stringResource(R.string.project_list_empty_state_second_row), color = D2, fontSize = 13.sp)
            }
        } else {
            val fmt = remember { SimpleDateFormat("yyyy-MM-dd HH:mm", Locale.getDefault()) }
            LazyColumn(Modifier.fillMaxSize()) {
                items(projects, key = { it.file.absolutePath }) { entry ->
                    ProjectRow(
                        entry = entry,
                        date = fmt.format(Date(entry.modified)),
                        onOpen = {
                            vm.openProject(entry.file)
                            if (vm.state.value.error == null) onOpened()
                        },
                        onRename = { renameTarget = entry },
                        onDuplicate = {
                            val base = entry.name
                            var n = 1
                            var candidate = "$base copy"
                            while (vm.store.list().any { it.name == candidate }) {
                                n++
                                candidate = "$base copy $n"
                            }
                            vm.store.save(candidate, vm.store.load(entry.file))
                            projects = vm.store.list()
                        },
                        onDelete = {
                            vm.store.delete(entry.file)
                            projects = vm.store.list()
                        },
                    )
                }
            }
        }
    }

    if (showCreate) {
        CreateProjectDialog(
            onDismiss = { showCreate = false },
            onCreate = { name, w, h, d, f ->
                vm.newProject(name, w, h, d, f)
                if (vm.state.value.error == null) {
                    projects = vm.store.list()
                    showCreate = false
                    onOpened()
                } else {
                    localError = vm.state.value.error
                    showCreate = false
                }
            },
        )
    }

    renameTarget?.let { target ->
        var text by remember(target) { mutableStateOf(target.name) }
        AlertDialog(
            onDismissRequest = { renameTarget = null },
            containerColor = A9,
            title = { Text(stringResource(R.string.rename), color = Color.White) },
            text = {
                OutlinedTextField(value = text, onValueChange = { text = it }, label = { Text(stringResource(R.string.project_name)) }, singleLine = true)
            },
            confirmButton = {
                TextButton(onClick = {
                    if (text.isNotBlank()) {
                        val renamed = vm.store.rename(target.file, text)
                        val cur = vm.state.value.projectFile
                        if (cur == target.file && renamed != cur) {
                            // Keep the open editor pointed at the renamed file.
                            vm.openProject(renamed)
                        }
                        projects = vm.store.list()
                    }
                    renameTarget = null
                }) { Text(stringResource(R.string.rename), color = Y1) }
            },
            dismissButton = { TextButton(onClick = { renameTarget = null }) { Text(stringResource(R.string.cancel), color = D2) } },
        )
    }
}

/** Project list row: 80dp high, 64dp rounded (5dp) thumbnail, 16sp bold title, 13sp details. */
@Composable
private fun ProjectRow(
    entry: ProjectStore.ProjectEntry,
    date: String,
    onOpen: () -> Unit,
    onRename: () -> Unit,
    onDuplicate: () -> Unit,
    onDelete: () -> Unit,
) {
    var details by remember(entry.file, entry.modified) { mutableStateOf(date) }
    LaunchedEffect(entry.file, entry.modified) {
        details = withContext(Dispatchers.IO) {
            runCatching {
                val s = RustEngine.summary(entry.file.readText())
                "$date · ${s.width}x${s.height} · ${s.totalTime.roundToInt()} ms · ${s.fps} fps · ${s.layers.size} layers"
            }.getOrDefault(date)
        }
    }
    Column(Modifier.fillMaxWidth().background(A10)) {
        Row(
            Modifier.fillMaxWidth().height(80.dp).clickable(onClick = onOpen).padding(start = 14.dp, end = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ProjectThumbnail(entry.file, entry.modified)
            Column(Modifier.weight(1f).padding(start = 12.dp)) {
                Text(
                    entry.name,
                    color = Color(0xFFE7ECF5),
                    fontSize = 16.sp,
                    fontWeight = FontWeight.Bold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(details, color = I2, fontSize = 13.sp, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.padding(top = 2.dp))
            }
            Column(horizontalAlignment = Alignment.End) {
                TextButton(onClick = onRename, contentPadding = androidx.compose.foundation.layout.PaddingValues(horizontal = 6.dp, vertical = 0.dp)) {
                    Text(stringResource(R.string.rename), color = D2, fontSize = 11.sp)
                }
                Row {
                    TextButton(onClick = onDuplicate, contentPadding = androidx.compose.foundation.layout.PaddingValues(horizontal = 6.dp, vertical = 0.dp)) {
                        Text(stringResource(R.string.duplicate), color = D2, fontSize = 11.sp)
                    }
                    TextButton(onClick = onDelete, contentPadding = androidx.compose.foundation.layout.PaddingValues(horizontal = 6.dp, vertical = 0.dp)) {
                        Text(stringResource(R.string.delete), color = Color(0xFFF16586), fontSize = 11.sp)
                    }
                }
            }
        }
        HorizontalDivider(thickness = 0.5.dp, color = G3.copy(alpha = 0.25f))
    }
}

/** 64dp thumbnail rendered by the Rust engine from the saved project (first frame). */
@Composable
private fun ProjectThumbnail(file: File, modified: Long) {
    var bmp by remember(file, modified) { mutableStateOf<androidx.compose.ui.graphics.ImageBitmap?>(null) }
    LaunchedEffect(file, modified) {
        bmp = withContext(Dispatchers.IO) {
            runCatching {
                val xml = file.readText()
                val s = RustEngine.summary(xml)
                val scale = (128f / max(s.width, s.height).coerceAtLeast(1)).coerceAtMost(1f)
                val w = (s.width * scale).roundToInt().coerceAtLeast(1)
                val h = (s.height * scale).roundToInt().coerceAtLeast(1)
                val bytes = RustEngine.renderPng(xml, 0f, w, h)
                BitmapFactory.decodeByteArray(bytes, 0, bytes.size)?.asImageBitmap()
            }.getOrNull()
        }
    }
    Box(
        Modifier.size(64.dp).clip(RoundedCornerShape(5.dp)).background(G1),
        contentAlignment = Alignment.Center,
    ) {
        if (bmp != null) {
            Image(
                bitmap = bmp!!,
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize(),
            )
        } else {
            Text("R", color = A2, fontSize = 22.sp, fontWeight = FontWeight.Bold)
        }
    }
}

@Composable
private fun CreateProjectDialog(
    onDismiss: () -> Unit,
    onCreate: (String, Int, Int, Float, Float) -> Unit,
) {
    var name by remember { mutableStateOf("") }
    var width by remember { mutableStateOf("1080") }
    var height by remember { mutableStateOf("1920") }
    var duration by remember { mutableStateOf("5000") }
    var fps by remember { mutableStateOf("30") }
    var error by remember { mutableStateOf<String?>(null) }

    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = A9,
        title = { Text(stringResource(R.string.create_new_project), color = Color.White) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedTextField(value = name, onValueChange = { name = it }, label = { Text(stringResource(R.string.project_name)) }, singleLine = true, modifier = Modifier.fillMaxWidth())
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedTextField(
                        value = width, onValueChange = { width = it.filter(Char::isDigit) },
                        label = { Text("Width") }, singleLine = true, modifier = Modifier.weight(1f),
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                    )
                    OutlinedTextField(
                        value = height, onValueChange = { height = it.filter(Char::isDigit) },
                        label = { Text("Height") }, singleLine = true, modifier = Modifier.weight(1f),
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                    )
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedTextField(
                        value = duration, onValueChange = { duration = it.filter(Char::isDigit) },
                        label = { Text("Duration (ms)") }, singleLine = true, modifier = Modifier.weight(1f),
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                    )
                    OutlinedTextField(
                        value = fps, onValueChange = { fps = it.filter { c -> c.isDigit() || c == '.' } },
                        label = { Text("FPS") }, singleLine = true, modifier = Modifier.weight(1f),
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                    )
                }
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    listOf("1080x1920", "1080x1080", "1920x1080", "720x1280").forEach { preset ->
                        val (pw, ph) = preset.split("x")
                        OutlinedButton(
                            onClick = { width = pw; height = ph },
                            contentPadding = androidx.compose.foundation.layout.PaddingValues(horizontal = 8.dp, vertical = 4.dp),
                        ) { Text(preset, fontSize = 10.sp, color = D2) }
                    }
                }
                error?.let { Text(it, color = MaterialTheme.colorScheme.error, fontSize = 12.sp) }
            }
        },
        confirmButton = {
            Button(
                onClick = {
                    val w = width.toIntOrNull() ?: 0
                    val h = height.toIntOrNull() ?: 0
                    val d = duration.toFloatOrNull() ?: 0f
                    val f = fps.toFloatOrNull() ?: 0f
                    if (w !in 16..8192 || h !in 16..8192) {
                        error = "Width and height must be between 16 and 8192"
                    } else if (d <= 0f) {
                        error = "Duration must be greater than 0 ms"
                    } else if (f !in 1f..240f) {
                        error = "FPS must be between 1 and 240"
                    } else {
                        onCreate(name, w, h, d, f)
                    }
                },
                colors = ButtonDefaults.buttonColors(containerColor = E1, contentColor = Color(0xFF0C0D13)),
            ) { Text(stringResource(R.string.create_new_project)) }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.cancel), color = D2) } },
    )
}
