// Обработчик звука для страницы «Диалоги»: передаёт кусочки записи с микрофона из звукового
// потока в основной код страницы (src/dialogs/session.ts). Лежит отдельным файлом, потому что
// правила безопасности программы (CSP) не разрешают загружать код из памяти (blob:).
class MicRecorder extends AudioWorkletProcessor {
  process(inputs) {
    const channel = inputs[0][0];
    if (channel) this.port.postMessage(channel.slice(0));
    return true;
  }
}
registerProcessor("mic-recorder", MicRecorder);
