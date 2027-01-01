package app.yapadoo

import com.sun.net.httpserver.HttpServer
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.ByteArrayOutputStream
import java.io.File
import java.net.InetSocketAddress
import java.nio.file.Files
import java.security.MessageDigest
import java.util.zip.GZIPOutputStream
import kotlin.random.Random

class DownloadsTest {
    private val model = Random(1).nextBytes(300_000)
    private val zipped = ByteArrayOutputStream().also { to -> GZIPOutputStream(to).use { it.write(model) } }.toByteArray()
    private val sum = MessageDigest.getInstance("SHA-256").digest(zipped).joinToString("") { "%02x".format(it) }
    private val folder: File = Files.createTempDirectory("yapadoo").toFile()
    private val file = File(folder, "models/en.tzf")
    private val server = HttpServer.create(InetSocketAddress("127.0.0.1", 0), 0).apply {
        createContext("/whole") { it.sendResponseHeaders(200, zipped.size.toLong()); it.responseBody.use { body -> body.write(zipped) } }
        createContext("/half") {
            it.sendResponseHeaders(200, zipped.size.toLong())
            it.responseBody.write(zipped, 0, zipped.size / 2)
            it.close()
        }
        start()
    }
    private val address = "http://127.0.0.1:${server.address.port}"

    @After
    fun clean() {
        server.stop(0)
        folder.deleteRecursively()
    }

    @Test
    fun unzipsWhatArrivesWhole() {
        var received = 0
        fetch("$address/whole", file, sum) { received += it }
        assertArrayEquals(model, file.readBytes())
        assertEquals(zipped.size, received)
    }

    @Test
    fun keepsNothingElse() {
        for ((path, expected) in listOf("whole" to "0", "half" to sum, "missing" to sum)) {
            assertThrows(Problem::class.java) { fetch("$address/$path", file, expected) {} }
            assertTrue(path, file.parentFile!!.list().isNullOrEmpty())
        }
    }
}
