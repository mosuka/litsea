package io.github.mosuka.litsea.example

import java.io.File
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.ensureActive

/** The server does not have a model. */
class NoSuchModelException(name: String) : IOException(name)

/**
 * The models, each downloaded when it is first needed and then kept on the device.
 *
 * @param directory where the models of this version of the app are kept; its parent has nothing but
 *   the directories of the versions
 * @param url gives the URL of a model for its file name
 */
class ModelStore(private val directory: File, private val url: (String) -> String) {
    /**
     * Of the downloads, which are not in the scope of the caller: a thread that waits for the
     * network cannot be stopped, and a caller that no longer needs a model does not wait for it.
     */
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    /**
     * The bytes of a model.
     *
     * @param name the file name of the model
     * @param progress called during a download, with the part that is there, from 0 to 1
     * @throws NoSuchModelException if the server does not have the model
     * @throws IOException if the download fails: it starts anew the next time
     */
    suspend fun load(name: String, progress: (Float) -> Unit): ByteArray {
        val file = directory.resolve(name)
        val model = scope.async {
            if (!file.exists()) {
                download(name, file) { part ->
                    ensureActive()
                    part?.let(progress)
                }
            }
            file.readBytes()
        }
        try {
            return model.await()
        } finally {
            // It ends when the next bytes come, or none come in time.
            model.cancel()
        }
    }

    /** Removes a model, which [load] then downloads again. */
    fun remove(name: String) {
        directory.resolve(name).delete()
    }

    /** @param each called when bytes came, with the part that is there when the length is known */
    private fun download(name: String, file: File, each: (Float?) -> Unit) {
        // Another version of the app may need other models.
        directory.parentFile?.listFiles { it != directory }?.forEach { it.deleteRecursively() }
        directory.mkdirs()

        val connection = URL(url(name)).openConnection() as HttpURLConnection
        connection.connectTimeout = TIMEOUT
        connection.readTimeout = TIMEOUT
        // Compressed, the length would not be that of the model.
        connection.setRequestProperty("Accept-Encoding", "identity")
        // It gets the name of the model when it is complete.
        val part = File.createTempFile(name, ".part", directory)
        try {
            when (val status = connection.responseCode) {
                HttpURLConnection.HTTP_OK -> {}
                HttpURLConnection.HTTP_NOT_FOUND -> throw NoSuchModelException(name)
                else -> throw IOException("$name: HTTP status $status")
            }
            // The connection throws when it ends before that length.
            val length = connection.contentLengthLong
            var done = 0L
            connection.inputStream.use { input ->
                part.outputStream().use { output ->
                    val buffer = ByteArray(64 * 1024)
                    while (true) {
                        val count = input.read(buffer)
                        if (count < 0) break
                        output.write(buffer, 0, count)
                        done += count
                        each(if (length > 0) done.toFloat() / length else null)
                    }
                }
            }
            if (!part.renameTo(file)) {
                throw IOException("$file cannot be written")
            }
        } finally {
            part.delete()
            connection.disconnect()
        }
    }

    private companion object {
        /** How long to wait for a connection, and then for the next bytes, in milliseconds. */
        const val TIMEOUT = 30_000
    }
}
