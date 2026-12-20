# StreamPeerUDS

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [StreamPeerSocket](type-StreamPeerSocket.md) → [StreamPeer](type-StreamPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StreamPeerUDS.xml)

Узел потока, обрабатывающий соединения UNIX Domain Socket (UDS).

Объект потока, обрабатывающий соединения UNIX Domain Socket (UDS). Этот объект может использоваться для подключения к серверам UDS или возвращаться к сервером UDS. Сокеты домена Unix обеспечивают межпроцессное взаимодействие на одной машине с использованием пространства имен файловой системы.
**Примечание:** Сокеты домена UNIX доступны только в UNIX-подобных системах (Linux, macOS и т. д.) и не поддерживаются в Windows.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-d7d0d1f9b064c6"></a>

### `bind(path: String) → int`

[stream_peer_uds.cpp, строка 51](../source/core/f0b5d4d85d9a17.html#f2)

Перечисление результата `Error`

Открывает UDS-сокет и привязывает его к указанному пути к сокету.
Этот метод, как правило, не требуется и используется только для того, чтобы заставить последующий вызов `connect_to_host` использовать указанный `path` в качестве исходного адреса.

<a id="entry-b526536e1532bb"></a>

### `connect_to_host(path: String) → int`

[stream_peer_uds.cpp, строка 65](../source/core/f0b5d4d85d9a17.html#f3)

Перечисление результата `Error`

Устанавливает соединение с указанным путем к сокету домена UNIX. Возвращает `OK` в случае успеха.

<a id="entry-d4512fc88546ce"></a>

### `get_connected_path() → String`

[stream_peer_uds.cpp, строка 99](../source/core/f0b5d4d85d9a17.html#f4)

Модификаторы `const`

Возвращает путь к сокету этого узла.

## Реализация в исходниках

- [core/io/stream_peer_uds.cpp](../source/core/f0b5d4d85d9a17.html)
