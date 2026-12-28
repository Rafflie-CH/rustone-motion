package com.rusone.motion.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import com.rusone.motion.EditorViewModel
import com.rusone.motion.engine.ProjectStore
import com.rusone.motion.engine.RustEngine
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

@Composable
fun DashboardScreen(vm: EditorViewModel, onOpened: () -> Unit) {
    val state by vm.state.collectAsState()
    var projects by remember { mutableStateOf(vm.store.list()) }
    var name by remember { mutableStateOf("") }
    var width by remember { mutableStateOf("1080") }
    var height by remember { mutableStateOf("1920") }
    var duration by remember { mutableStateOf("5000") }
    var fps by remember { mutableStateOf("30") }
    var engineVersion by remember { mutableStateOf("") }
    var localError by remember { mutableStateOf<String?>(null) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(16.dp)
            .verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Text("RustOne Motion", style = MaterialTheme.typography.headlineMedium)
        Text("Edit Berat di HP Ringan. Ditenagai Rust.", style = MaterialTheme.typography.bodyMedium)
        Text(
            if (engineVersion.isBlank()) "engine: loading…" else "engine: $engineVersion",
            style = MaterialTheme.typography.labelSmall,
        )

        // Load the native library lazily so a missing .so shows a real error instead of a crash.
        androidx.compose.runtime.LaunchedEffect(Unit) {
            engineVersion = try {
                RustEngine.version()
            } catch (t: Throwable) {
                "native library error: ${t.message}"
            }
        }

        HorizontalDivider()
        Text("New project", style = MaterialTheme.typography.titleMedium)
        OutlinedTextField(
            value = name,
            onValueChange = { name = it },
            label = { Text("Project name") },
            modifier = Modifier.fillMaxWidth(),
            singleLine = true,
        )
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
            OutlinedTextField(
                value = width, onValueChange = { width = it.filter(Char::isDigit) },
                label = { Text("Width") }, modifier = Modifier.weight(1f), singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
            )
            OutlinedTextField(
                value = height, onValueChange = { height = it.filter(Char::isDigit) },
                label = { Text("Height") }, modifier = Modifier.weight(1f), singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
            )
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
            OutlinedTextField(
                value = duration, onValueChange = { duration = it.filter(Char::isDigit) },
                label = { Text("Duration (ms)") }, modifier = Modifier.weight(1f), singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
            )
            OutlinedTextField(
                value = fps, onValueChange = { fps = it.filter { c -> c.isDigit() || c == '.' } },
                label = { Text("FPS") }, modifier = Modifier.weight(1f), singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
            )
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf("1080x1920" to 0, "1080x1080" to 1, "1920x1080" to 2, "720x1280" to 3).forEach { (label, idx) ->
                OutlinedButton(onClick = {
                    when (idx) {
                        0 -> { width = "1080"; height = "1920" }
                        1 -> { width = "1080"; height = "1080" }
                        2 -> { width = "1920"; height = "1080" }
                        3 -> { width = "720"; height = "1280" }
                    }
                }) { Text(label) }
            }
        }
        Button(onClick = {
            val w = width.toIntOrNull() ?: 0
            val h = height.toIntOrNull() ?: 0
            val d = duration.toFloatOrNull() ?: 0f
            val f = fps.toFloatOrNull() ?: 0f
            if (w !in 16..8192 || h !in 16..8192) {
                localError = "Width and height must be between 16 and 8192"
            } else if (d <= 0f) {
                localError = "Duration must be greater than 0 ms"
            } else if (f !in 1f..240f) {
                localError = "FPS must be between 1 and 240"
            } else {
                localError = null
                vm.newProject(name, w, h, d, f)
                if (vm.state.value.error == null) onOpened()
            }
        }) { Text("Create project") }

        (localError ?: state.error)?.let { Text(it, color = MaterialTheme.colorScheme.error) }

        HorizontalDivider()
        Text("Projects (${projects.size})", style = MaterialTheme.typography.titleMedium)
        if (projects.isEmpty()) {
            Text("No saved projects yet.", style = MaterialTheme.typography.bodySmall)
        }
        val fmt = remember { SimpleDateFormat("yyyy-MM-dd HH:mm", Locale.getDefault()) }
        projects.forEach { entry ->
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(entry.name, style = MaterialTheme.typography.titleSmall)
                    Text(fmt.format(Date(entry.modified)), style = MaterialTheme.typography.labelSmall)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Button(onClick = {
                            vm.openProject(entry.file)
                            if (vm.state.value.error == null) onOpened()
                        }) { Text("Open") }
                        OutlinedButton(onClick = {
                            vm.store.delete(entry.file)
                            projects = vm.store.list()
                        }) { Text("Delete") }
                    }
                }
            }
        }
        state.error?.let { Text(it, color = MaterialTheme.colorScheme.error) }
        Spacer(Modifier.height(24.dp))
    }
}
