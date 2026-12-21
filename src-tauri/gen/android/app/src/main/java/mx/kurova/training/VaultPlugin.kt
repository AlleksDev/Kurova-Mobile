package mx.kurova.training

import android.app.Activity
import android.net.Uri
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import net.openid.appauth.AuthorizationRequest
import net.openid.appauth.AuthorizationResponse
import net.openid.appauth.AuthorizationService
import net.openid.appauth.AuthorizationServiceConfiguration
import net.openid.appauth.ResponseTypeValues
import net.openid.appauth.CodeVerifierUtil
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import app.tauri.plugin.Invoke
import java.security.KeyStore
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

@TauriPlugin
class VaultPlugin(private val host: Activity): Plugin(host) {
    @Command
    fun signIn(invoke: Invoke) {
        val issuer = Uri.parse(BuildConfig.KUROVA_ISSUER)
        val client = BuildConfig.KUROVA_CLIENT
        if (issuer.scheme != "https" || client.isBlank()) {
            invoke.reject("Proveedor sin configurar")
            return
        }
        AuthorizationServiceConfiguration.fetchFromIssuer(issuer) { config, error ->
            if (error != null || config == null || config.authorizationEndpoint.scheme != "https" ||
                config.tokenEndpoint.scheme != "https" || config.discoveryDoc?.issuer != issuer.toString()) {
                invoke.reject("Proveedor no disponible")
            } else {
                val request = AuthorizationRequest.Builder(config, client, ResponseTypeValues.CODE,
                    Uri.parse("mx.kurova.training:/oauth2redirect"))
                    .setScope("openid")
                    .setCodeVerifier(CodeVerifierUtil.generateRandomCodeVerifier())
                    .build()
                val service = AuthorizationService(host)
                try {
                    startActivityForResult(invoke, service.getAuthorizationRequestIntent(request), "authorized")
                } catch (_: Exception) { invoke.reject("Navegador no disponible") }
                finally { service.dispose() }
            }
        }
    }

    @ActivityCallback
    private fun authorized(invoke: Invoke, result: ActivityResult) {
        val response = result.data?.let { AuthorizationResponse.fromIntent(it) }
        if (response == null || response.state == null || response.state != response.request.state ||
            response.authorizationCode == null || response.request.codeVerifier == null) {
            invoke.reject("Acceso cancelado")
            return
        }
        val service = AuthorizationService(host)
        service.performTokenRequest(response.createTokenExchangeRequest()) { token, error ->
            service.dispose()
            if (error != null || token?.accessToken == null) invoke.reject("Acceso no disponible")
            else {
                val body = JSObject()
                body.put("token", token.accessToken)
                invoke.resolve(body)
            }
        }
    }

    @Command
    @Synchronized
    fun openVault(invoke: Invoke) {
        try {
            val alias = "kurova-guest-v2"
            val prefs = host.getSharedPreferences("vault", 0)
            val encrypted = prefs.getString("wrapped", null)
            val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
            val wrapping = store.getKey(alias, null) as? SecretKey ?: run {
                check(encrypted == null)
                val spec = KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                    .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                    .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                    .setKeySize(256).build()
                KeyGenerator.getInstance("AES", "AndroidKeyStore").apply { init(spec) }.generateKey()
            }
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            val secret = if (encrypted == null) {
                val bytes = ByteArray(32).also { SecureRandom().nextBytes(it) }
                cipher.init(Cipher.ENCRYPT_MODE, wrapping)
                val wrapped = cipher.iv + cipher.doFinal(bytes)
                check(prefs.edit().putString("wrapped", Base64.encodeToString(wrapped, Base64.NO_WRAP)).commit())
                bytes
            } else {
                val wrapped = Base64.decode(encrypted, Base64.NO_WRAP)
                cipher.init(Cipher.DECRYPT_MODE, wrapping, GCMParameterSpec(128, wrapped, 0, 12))
                cipher.doFinal(wrapped, 12, wrapped.size - 12)
            }
            val response = JSObject()
            response.put("key", secret.joinToString("") { "%02x".format(it) })
            secret.fill(0)
            invoke.resolve(response)
        } catch (_: Exception) { invoke.reject("Keystore unavailable") }
    }
}
