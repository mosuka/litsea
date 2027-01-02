package io.github.mosuka.litsea.example.test;

import android.content.res.AssetManager;
import android.os.SystemClock;
import java.io.BufferedReader;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.util.List;
import java.util.concurrent.CopyOnWriteArrayList;

/**
 * Serves the models in the assets of the tests to the example, on the device itself: neither the
 * network nor the machine that runs the tests has a part in it, and it can fail as a test asks.
 */
final class ModelServer implements AutoCloseable {
  /** The port, which the example has in its URL of the models. */
  private static final int PORT = 8765;

  /** What the example is to be built with. */
  static final String OPTION = "-Plitsea.modelsUrl=http://localhost:" + PORT;

  /** What the server does with a request. */
  enum Answer {
    /** Sends the model. */
    MODEL,
    /** Says that there is no such model. */
    NOT_FOUND,
    /** Ends the connection after half of the model. */
    HALF,
    /** Sends half of the model, and then nothing, until the client leaves. */
    STALL,
    /** Sends nothing, until the client leaves. */
    SILENCE,
    /** Sends a page, with success, as a network does that asks to log in. */
    PAGE
  }

  private final AssetManager assets;
  private final ServerSocket socket;
  private final Thread acceptor;
  private final List<String> requests = new CopyOnWriteArrayList<>();
  private volatile Answer answer = Answer.MODEL;

  ModelServer(AssetManager assets) throws IOException {
    this.assets = assets;
    this.socket = new ServerSocket(PORT, 50, InetAddress.getByName("localhost"));
    this.acceptor = start(this::accept);
  }

  /** What to do with the requests from now on. */
  void answer(Answer answer) {
    this.answer = answer;
  }

  /** The names of the models that were asked for, in order. */
  List<String> requests() {
    return requests;
  }

  /** Waits until there are as many requests, since the start. */
  void waitForRequests(int count) {
    long deadline = System.nanoTime() + 10_000_000_000L;
    while (requests.size() < count) {
      if (System.nanoTime() > deadline) {
        throw new AssertionError("not " + count + " requests, but " + requests);
      }
      SystemClock.sleep(50);
    }
  }

  /**
   * Stops the server, and waits until its port is free: the system keeps the socket for as long as
   * a thread is in {@code accept()}, which the close only wakes up.
   */
  @Override
  public void close() throws IOException {
    socket.close();
    try {
      acceptor.join(10_000);
    } catch (InterruptedException e) {
      throw new AssertionError("interrupted while the server stops", e);
    }
    if (acceptor.isAlive()) {
      throw new AssertionError("the server does not stop");
    }
  }

  private static Thread start(Runnable task) {
    Thread thread = new Thread(task, "ModelServer");
    thread.setDaemon(true);
    thread.start();
    return thread;
  }

  private void accept() {
    while (true) {
      Socket client;
      try {
        client = socket.accept();
      } catch (IOException e) {
        // The server is closed.
        return;
      }
      start(() -> {
        try (Socket connection = client) {
          respond(connection);
        } catch (IOException e) {
          // The client left.
        }
      });
    }
  }

  private void respond(Socket client) throws IOException {
    BufferedReader request =
        new BufferedReader(
            new InputStreamReader(client.getInputStream(), StandardCharsets.US_ASCII));
    // "GET /<name> HTTP/1.1", and then the headers, up to an empty line.
    String name = request.readLine().split(" ")[1].substring(1);
    while (!request.readLine().isEmpty()) {}
    Answer answer = this.answer;
    requests.add(name);

    OutputStream response = client.getOutputStream();
    if (answer == Answer.SILENCE) {
      request.read();
      return;
    }
    if (answer == Answer.NOT_FOUND) {
      sendHead(response, "404 Not Found", 0);
      return;
    }
    byte[] body =
        answer == Answer.PAGE ? "<html></html>".getBytes(StandardCharsets.US_ASCII) : read(name);
    boolean isWhole = answer == Answer.MODEL || answer == Answer.PAGE;
    sendHead(response, "200 OK", body.length);
    response.write(body, 0, isWhole ? body.length : body.length / 2);
    if (answer == Answer.STALL) {
      request.read();
    }
  }

  private static void sendHead(OutputStream response, String status, int length)
      throws IOException {
    String head =
        "HTTP/1.1 " + status + "\r\nContent-Length: " + length + "\r\nConnection: close\r\n\r\n";
    response.write(head.getBytes(StandardCharsets.US_ASCII));
  }

  private byte[] read(String name) throws IOException {
    ByteArrayOutputStream bytes = new ByteArrayOutputStream();
    try (InputStream model = assets.open(name)) {
      byte[] buffer = new byte[64 * 1024];
      for (int count = model.read(buffer); count >= 0; count = model.read(buffer)) {
        bytes.write(buffer, 0, count);
      }
    }
    return bytes.toByteArray();
  }
}
