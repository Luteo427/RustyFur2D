# PacketPeerDTLS

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PacketPeer](type-PacketPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PacketPeerDTLS.xml)

Пакетный пир DTLS.

Этот класс представляет одноранговое соединение DTLS. Его можно использовать для подключения к серверу DTLS, и он возвращается `DTLSServer.take_connection`.
**Примечание:** При экспорте в Android обязательно включите разрешение `INTERNET` в предустановке экспорта Android перед экспортом проекта или использованием развертывания в один клик. В противном случае сетевое взаимодействие любого рода будет заблокировано Android.
**Предупреждение:** Отзыв сертификата TLS и закрепление сертификата в настоящее время не поддерживаются. Отозванные сертификаты принимаются, если они в остальном действительны. Если это вызывает беспокойство, вы можете использовать автоматически управляемые сертификаты с коротким сроком действия.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-c2c2e1e49ef58d"></a>

### `connect_to_peer(packet_peer: PacketPeerUDP, hostname: String, client_options: TLSOptions = null) → int`

Перечисление результата `Error`

Подключает `packet_peer`, начиная рукопожатие DTLS, используя базовый [PacketPeerUDP](type-PacketPeerUDP.md), который должен быть подключен (см. `PacketPeerUDP.connect_to_host`). При желании можно указать `client_options`, которые будут использоваться при проверке соединений TLS. См. `TLSOptions.client` и `TLSOptions.client_unsafe`.

<a id="entry-f44582785e9c86"></a>

### `disconnect_from_peer() → void`

Отключает данный одноранговый узел, завершая сеанс DTLS.

<a id="entry-65ca05cb5945dd"></a>

### `get_status() → int`

Модификаторы `const`

Перечисление результата `PacketPeerDTLS.Status`

Возвращает статус соединения.

<a id="entry-b465785d4ec118"></a>

### `poll() → void`

Опросите соединение для проверки входящих пакетов. Вызывайте его часто, чтобы обновить статус и поддерживать работоспособность соединения.

## Константы и перечисления

<a id="entry-52de1bc61c1a45"></a>

### `STATUS_DISCONNECTED`

Значение `0` · Перечисление `Status`

Статус, представляющий отключенный [PacketPeerDTLS](type-PacketPeerDTLS.md).

<a id="entry-815e26271b30b8"></a>

### `STATUS_HANDSHAKING`

Значение `1` · Перечисление `Status`

Статус, представляющий [PacketPeerDTLS](type-PacketPeerDTLS.md), который в данный момент выполняет рукопожатие с удаленным партнером.

<a id="entry-448539fa337276"></a>

### `STATUS_CONNECTED`

Значение `2` · Перечисление `Status`

Статус, представляющий [PacketPeerDTLS](type-PacketPeerDTLS.md), который подключен к удаленному одноранговому узлу.

<a id="entry-8fb645626f135d"></a>

### `STATUS_ERROR`

Значение `3` · Перечисление `Status`

Статус, представляющий [PacketPeerDTLS](type-PacketPeerDTLS.md) в состоянии общей ошибки.

<a id="entry-c60d0c9357c4db"></a>

### `STATUS_ERROR_HOSTNAME_MISMATCH`

Значение `4` · Перечисление `Status`

Статус ошибки, указывающий на несоответствие домена сертификата DTLS, представленного хостом, и домена, запрошенного для проверки.

## Реализация в исходниках

- [core/io/packet_peer_dtls.cpp](../source/core/3a91beafd962e7.html)
