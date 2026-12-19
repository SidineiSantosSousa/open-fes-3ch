package br.fes.app

import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties.BLOCK_MODE_GCM
import android.security.keystore.KeyProperties.ENCRYPTION_PADDING_NONE
import android.security.keystore.KeyProperties.KEY_ALGORITHM_AES
import android.security.keystore.KeyProperties.PURPOSE_DECRYPT
import android.security.keystore.KeyProperties.PURPOSE_ENCRYPT
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** AES-GCM com uma chave que não sai do AndroidKeyStore. Guarda 12 bytes de início e depois o texto cifrado. */
internal class CofreAndroid : Cofre {
    private fun chave(): SecretKey? = KeyStore.getInstance(LOJA).apply { load(null) }.getKey(NOME, null) as SecretKey?

    private fun nova(): SecretKey = KeyGenerator.getInstance(KEY_ALGORITHM_AES, LOJA).apply {
        init(KeyGenParameterSpec.Builder(NOME, PURPOSE_ENCRYPT or PURPOSE_DECRYPT).setBlockModes(BLOCK_MODE_GCM).setEncryptionPaddings(ENCRYPTION_PADDING_NONE).setKeySize(256).build())
    }.generateKey()

    override fun fecha(b: ByteArray): ByteArray = Cipher.getInstance(CIFRA).run { init(Cipher.ENCRYPT_MODE, chave() ?: nova()); iv + doFinal(b) }
    override fun abre(b: ByteArray): ByteArray = Cipher.getInstance(CIFRA).run { init(Cipher.DECRYPT_MODE, checkNotNull(chave()), GCMParameterSpec(128, b, 0, INICIO)); doFinal(b, INICIO, b.size - INICIO) }

    private companion object { const val LOJA = "AndroidKeyStore"; const val NOME = "fes"; const val CIFRA = "AES/GCM/NoPadding"; const val INICIO = 12 }
}
