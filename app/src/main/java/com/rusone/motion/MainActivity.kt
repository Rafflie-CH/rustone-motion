package com.rusone.motion

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color
import androidx.lifecycle.viewmodel.compose.viewModel
import com.rusone.motion.ui.DashboardScreen
import com.rusone.motion.ui.EditorScreen

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            RustOneTheme {
                val vm: EditorViewModel = viewModel()
                AppRoot(vm)
            }
        }
    }
}

@Composable
private fun RustOneTheme(content: @Composable () -> Unit) {
    val scheme = darkColorScheme(
        primary = Color(0xFF35C6F4),
        onPrimary = Color(0xFF04121A),
        secondary = Color(0xFFE07A3C),
        background = Color(0xFF10141F),
        surface = Color(0xFF171C2A),
        surfaceVariant = Color(0xFF232A3C),
        onBackground = Color(0xFFE7ECF5),
        onSurface = Color(0xFFE7ECF5),
        error = Color(0xFFFF6B6B),
    )
    MaterialTheme(colorScheme = scheme, content = content)
}

@Composable
private fun AppRoot(vm: EditorViewModel) {
    var inEditor by rememberSaveable { mutableStateOf(false) }
    val state by vm.state.collectAsState()
    if (inEditor) {
        EditorScreen(vm, state, onBack = { inEditor = false })
    } else {
        DashboardScreen(vm, onOpened = { inEditor = true })
    }
}
