# StreamPeerGZIP

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [StreamPeer](type-StreamPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StreamPeerGZIP.xml)

Потоковый узел, который обрабатывает сжатие/распаковку GZIP и deflate.

Этот класс позволяет сжимать или распаковывать данные с помощью GZIP/deflate в потоковом режиме. Это особенно полезно при сжатии или распаковке файлов, которые должны быть отправлены по сети без необходимости выделения их всех в памяти.
После запуска потока с помощью `start_compression` (или `start_decompression`), вызов `StreamPeer.put_partial_data` для этого потока сожмет (или распакует) данные, записав их во внутренний буфер. Вызов `StreamPeer.get_available_bytes` вернет ожидающие байты во внутреннем буфере, а `StreamPeer.get_partial_data` извлечет из него сжатые (или распакованные) байты. Когда поток завершится, необходимо вызвать `finish`, чтобы убедиться, что внутренний буфер правильно очищен (не забудьте вызвать `StreamPeer.get_available_bytes` в последний раз, чтобы проверить, нужно ли считывать дополнительные данные после этого).

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[stream_peer_gzip.cpp, строка 62](../source/core/f3761fbd779137.html#f3)

Очищает этот поток, сбрасывая внутреннее состояние.

<a id="entry-e9aa56f0f37729"></a>

### `finish() → int`

[stream_peer_gzip.cpp, строка 194](../source/core/f3761fbd779137.html#f13)

Перечисление результата `Error`

Завершает поток, сжимая любой оставшийся буферизованный фрагмент. 
Вызвать его нужно только при сжатии.

<a id="entry-56150135b57200"></a>

### `start_compression(use_deflate: bool = false, buffer_size: int = 65535) → int`

[stream_peer_gzip.cpp, строка 68](../source/core/f3761fbd779137.html#f4)

Перечисление результата `Error`

Запустить поток в режиме сжатия с заданным `buffer_size`, если `use_deflate` равен `true`, вместо GZIP будет использоваться deflate.

<a id="entry-0307a8b5a86d70"></a>

### `start_decompression(use_deflate: bool = false, buffer_size: int = 65535) → int`

[stream_peer_gzip.cpp, строка 72](../source/core/f3761fbd779137.html#f5)

Перечисление результата `Error`

Запустить поток в режиме распаковки с заданным `buffer_size`, если `use_deflate` равен `true`, то вместо GZIP будет использоваться deflate.

## Реализация в исходниках

- [core/io/stream_peer_gzip.cpp](../source/core/f3761fbd779137.html)
