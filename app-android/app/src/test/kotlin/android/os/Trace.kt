@file:Suppress("unused", "UNUSED_PARAMETER")
package android.os

/** No computador não há Android, e a biblioteca das telas marca aqui cada vez que se refaz. Só com isto o [br.fes.app.telas.HojeTeste] roda sem celular. */
object Trace {
    @JvmStatic fun beginSection(nome: String) {}
    @JvmStatic fun endSection() {}
}
