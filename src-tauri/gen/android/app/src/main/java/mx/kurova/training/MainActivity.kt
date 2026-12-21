package mx.kurova.training

import android.os.Bundle
import android.view.View
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    // Some Android WebViews report zero CSS safe areas while drawing behind system bars.
    val content = findViewById<View>(android.R.id.content)
    val bars = WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val edges = insets.getInsets(bars)
      view.setPadding(edges.left, edges.top, edges.right, edges.bottom)
      insets.inset(edges.left, edges.top, edges.right, edges.bottom)
    }
    ViewCompat.requestApplyInsets(content)
  }
}
