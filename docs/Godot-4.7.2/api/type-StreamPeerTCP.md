# StreamPeerTCP

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [StreamPeerSocket](type-StreamPeerSocket.md) → [StreamPeer](type-StreamPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StreamPeerTCP.xml)

Потоковый узел, обрабатывающий TCP-соединения.

Потоковый одноранговый узел, обрабатывающий TCP-соединения. Этот объект может использоваться для подключения к TCP-серверам или также возвращается TCP-сервером.
**Примечание:** При экспорте в Android обязательно включите разрешение `INTERNET` в предустановке экспорта Android перед экспортом проекта или использованием развертывания в один клик. В противном случае сетевое взаимодействие любого рода будет заблокировано Android.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-d102e3d5bac6b3"></a>

### `bind(port: int, host: String = "*") → int`

[stream_peer_tcp.cpp, строка 47](../source/core/12bb01f2a0e923.html#f1)

Перечисление результата `Error`

Открывает сокет TCP и привязывает его к указанному локальному адресу. 
Этот метод обычно не нужен и используется только для принудительного использования последующего вызова `connect_to_host` указанного `host` и `port` в качестве исходного адреса. Это может быть желательно в некоторых методах сквозного NAT или при принудительном использовании исходного сетевого интерфейса.

<a id="entry-ced27eb5d48f49"></a>

### `connect_to_host(host: String, port: int) → int`

[stream_peer_tcp.cpp, строка 65](../source/core/12bb01f2a0e923.html#f2)

Перечисление результата `Error`

Подключается к указанной паре `host:port`. Имя хоста будет разрешено, если оно допустимо. Возвращает `OK` в случае успеха.

<a id="entry-e4c29d9da04ceb"></a>

### `get_connected_host() → String`

[stream_peer_tcp.cpp, строка 105](../source/core/12bb01f2a0e923.html#f4)

Модификаторы `const`

Возвращает IP-адрес этого однорангового узла.

<a id="entry-43277e63093ec7"></a>

### `get_connected_port() → int`

[stream_peer_tcp.cpp, строка 109](../source/core/12bb01f2a0e923.html#f5)

Модификаторы `const`

Возвращает порт данного однорангового узла.

<a id="entry-5cbe4b138d9b2d"></a>

### `get_local_port() → int`

[stream_peer_tcp.cpp, строка 113](../source/core/12bb01f2a0e923.html#f6)

Модификаторы `const`

Возвращает локальный порт, к которому привязан данный одноранговый узел.

<a id="entry-0fb64e417e194e"></a>

### `set_no_delay(enabled: bool) → void`

[stream_peer_tcp.cpp, строка 100](../source/core/12bb01f2a0e923.html#f3)

Если `enabled` равно `true`, пакеты будут отправляться немедленно. Если `enabled` равно `false` (по умолчанию), передача пакетов будет отложена и объединена с использованием [алгоритма Нагля](https://en.wikipedia.org/wiki/Nagle%27s_algorithm).
**Примечание:** Рекомендуется оставить этот параметр отключенным для приложений, которые отправляют большие пакеты или которым необходимо передавать много данных, так как его включение может уменьшить общую доступную пропускную способность.

## Реализация в исходниках

- [core/io/stream_peer_tcp.cpp](../source/core/12bb01f2a0e923.html)
