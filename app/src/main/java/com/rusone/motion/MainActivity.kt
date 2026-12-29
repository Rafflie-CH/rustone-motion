package com.rusone.motion

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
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

/** Colours from the reference resources (res/values/colors.xml): A10/A9/A3/Y1/E1/W1/B1. */
@Composable
private fun RustOneTheme(content: @Composable () -> Unit) {
    val scheme = darkColorScheme(
        primary = Color(0xFF29E59C),
        onPrimary = Color(0xFF0C0D13),
        secondary = Color(0xFF00FFA8),
        onSecondary = Color(0xFF0C0D13),
        background = Color(0xFF191B27),
        onBackground = Color(0xFFFFFFFF),
        surface = Color(0xFF202332),
        onSurface = Color(0xFFFFFFFF),
        surfaceVariant = Color(0xFF242636),
        onSurfaceVariant = Color(0xFFEAEAEC),
        error = Color(0xFFF16586),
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
