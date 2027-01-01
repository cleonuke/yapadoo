package app.yapadoo

import java.io.File
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.security.DigestInputStream
import java.security.MessageDigest
import java.util.zip.GZIPInputStream

/** Downloads the models that [codes] still need. [progress] gets the bytes done so far and the total. */
fun download(codes: List<String>, progress: (Long, Long) -> Unit) {
    val files = Core.askList("missing", codes).objects()
    val total = files.sumOf { it.getLong("bytes") }
    var done = 0L
    progress(done, total)
    for (file in files) {
        fetch(file.getString("url"), File(file.getString("path")), file.getString("sha256")) { bytes ->
            done += bytes
            progress(done, total)
        }
    }
}

/** Unzips while downloading. The file only appears under its real name once it is complete and its checksum matches. */
internal fun fetch(url: String, to: File, sha256: String, received: (Int) -> Unit) {
    val partial = File("$to.part")
    val hash = MessageDigest.getInstance("SHA-256")
    val connection = URL(url).openConnection() as HttpURLConnection
    try {
        connection.connectTimeout = 20_000
        connection.readTimeout = 30_000
        // Or the system would unzip it by itself, and the checksum is for the zipped file.
        connection.setRequestProperty("Accept-Encoding", "identity")
        if (connection.responseCode != 200) throw IOException("${connection.responseCode}")
        to.parentFile?.mkdirs()
        val counted = object : DigestInputStream(connection.inputStream, hash) {
            override fun read() = super.read().also { if (it >= 0) received(1) }
            override fun read(bytes: ByteArray, from: Int, length: Int) =
                super.read(bytes, from, length).also { if (it > 0) received(it) }
        }
        counted.use { zipped ->
            partial.outputStream().use { file -> GZIPInputStream(zipped, 64 * 1024).copyTo(file, 128 * 1024) }
            // The unzipper may stop before the very end, which the checksum needs.
            val rest = ByteArray(1024)
            do {
                val count = zipped.read(rest)
            } while (count >= 0)
        }
        if (hash.digest().joinToString("") { "%02x".format(it) } != sha256) throw Problem("The download arrived damaged. Try again.")
        if (!partial.renameTo(to)) throw IOException("rename")
    } catch (error: IOException) {
        val full = (to.parentFile?.usableSpace ?: 0) < 60_000_000
        throw Problem(
            if (full) "There isn’t enough free space on your phone." else "The download stopped. Check your internet connection and try again.",
        )
    } finally {
        partial.delete()
        connection.disconnect()
    }
}
