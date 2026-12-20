# WebRTCMultiplayerPeer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [MultiplayerPeer](type-MultiplayerPeer.md) → [PacketPeer](type-PacketPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/webrtc/doc_classes/WebRTCMultiplayerPeer.xml)

Простой интерфейс для создания одноранговой ячеистой сети, состоящей из [WebRTCPeerConnection](type-WebRTCPeerConnection.md), совместимой с [MultiplayerAPI](type-MultiplayerAPI.md).

Этот класс создает полную сетку [WebRTCPeerConnection](type-WebRTCPeerConnection.md) (одно соединение для каждого пира), которую можно использовать как `MultiplayerAPI.multiplayer_peer`.
Вы можете добавить каждый [WebRTCPeerConnection](type-WebRTCPeerConnection.md) с помощью `add_peer` или удалить их с помощью `remove_peer`. Пиры должны быть добавлены в `WebRTCPeerConnection.STATE_NEW` состоянии, чтобы позволить ему создавать соответствующие каналы. Этот класс не будет создавать предложения или задавать описания, он будет только опрашивать их и уведомлять о подключениях и отключениях.
При создании пира с помощью `create_client` или `create_server` метод `MultiplayerPeer.is_server_relay_supported` вернет `true`, что позволит обмениваться пирами и ретранслировать пакеты, если поддерживается реализацией [MultiplayerAPI](type-MultiplayerAPI.md). 
**Примечание:** При экспорте в Android убедитесь, что в настройках экспорта Android включено разрешение `INTERNET` перед экспортом проекта или использованием развертывания в один клик. В противном случае сетевое взаимодействие любого рода будет заблокировано Android.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-2c5d75a1cd3370"></a>

### `add_peer(peer: WebRTCPeerConnection, peer_id: int, unreliable_lifetime: int = 1) → int`

[webrtc_multiplayer_peer.cpp, строка 290](../source/modules/8f3172c8f29ab2.html#f19)

Перечисление результата `Error`

Добавьте нового пира в сетку с заданным `peer_id`. [WebRTCPeerConnection](type-WebRTCPeerConnection.md) должен находиться в состоянии `WebRTCPeerConnection.STATE_NEW`.
Будут созданы три канала для надежного, ненадежного и упорядоченного транспорта. Значение `unreliable_lifetime` будет передано в параметр `"maxPacketLifetime"` при создании ненадежных и упорядоченных каналов (см. `WebRTCPeerConnection.create_data_channel`).

<a id="entry-82312a3968f395"></a>

### `create_client(peer_id: int, channels_config: Array = []) → int`

[webrtc_multiplayer_peer.cpp, строка 196](../source/modules/8f3172c8f29ab2.html#f10)

Перечисление результата `Error`

Инициализируйте многопользовательский одноранговый узел как клиент с заданным `peer_id` (должен быть между 2 и 2147483647). В этом режиме вам следует вызывать `add_peer` только один раз и с `peer_id` из `1`. Этот режим включает `MultiplayerPeer.is_server_relay_supported`, позволяя верхнему слою [MultiplayerAPI](type-MultiplayerAPI.md) выполнять обмен одноранговыми узлами и ретрансляцию пакетов.
Вы можете дополнительно указать массив `channels_config` `MultiplayerPeer.TransferMode`, который будет использоваться для создания дополнительных каналов (WebRTC поддерживает только один режим передачи на канал).

<a id="entry-1db61a79dbe6de"></a>

### `create_mesh(peer_id: int, channels_config: Array = []) → int`

[webrtc_multiplayer_peer.cpp, строка 201](../source/modules/8f3172c8f29ab2.html#f11)

Перечисление результата `Error`

Инициализируйте многопользовательский узел как сетку (т. е. все узлы подключаются друг к другу) с заданным `peer_id` (должен быть в диапазоне от 1 до 2147483647).

<a id="entry-8b0bfb7263868f"></a>

### `create_server(channels_config: Array = []) → int`

[webrtc_multiplayer_peer.cpp, строка 192](../source/modules/8f3172c8f29ab2.html#f9)

Перечисление результата `Error`

Инициализируйте многопользовательский одноранговый узел как сервер (с уникальным идентификатором `1`). Этот режим включает `MultiplayerPeer.is_server_relay_supported`, позволяя верхнему слою [MultiplayerAPI](type-MultiplayerAPI.md) выполнять обмен одноранговыми узлами и ретрансляцию пакетов.
Вы можете дополнительно указать массив `channels_config` `MultiplayerPeer.TransferMode`, который будет использоваться для создания дополнительных каналов (WebRTC поддерживает только один режим передачи на канал).

<a id="entry-71b374c41f868f"></a>

### `get_peer(peer_id: int) → Dictionary`

[webrtc_multiplayer_peer.cpp, строка 273](../source/modules/8f3172c8f29ab2.html#f17)

Возвращает словарное представление однорангового узла с заданным `peer_id` с тремя ключами. `"connection"` содержит [WebRTCPeerConnection](type-WebRTCPeerConnection.md) к этому одноранговому узлу, `"channels"` — массив из трех [WebRTCDataChannel](type-WebRTCDataChannel.md) и `"connected"` — логическое значение, указывающее, подключено ли в данный момент одноранговое соединение (все три канала открыты).

<a id="entry-392c00ba48e351"></a>

### `get_peers() → Dictionary`

[webrtc_multiplayer_peer.cpp, строка 280](../source/modules/8f3172c8f29ab2.html#f18)

Возвращает словарь, ключами которого являются идентификаторы одноранговых узлов, а значениями — представление одноранговых узлов, как в `get_peer`.

<a id="entry-bb6c034319beec"></a>

### `has_peer(peer_id: int) → bool`

[webrtc_multiplayer_peer.cpp, строка 269](../source/modules/8f3172c8f29ab2.html#f16)

Возвращает `true`, если указанный `peer_id` находится в карте пиров (хотя он может быть не подключен).

<a id="entry-205decf593180e"></a>

### `remove_peer(peer_id: int) → void`

[webrtc_multiplayer_peer.cpp, строка 334](../source/modules/8f3172c8f29ab2.html#f20)

Удалить пир с заданным `peer_id` из сетки. Если пир был подключен и для него был отправлен `MultiplayerPeer.peer_connected`, то будет отправлен `MultiplayerPeer.peer_disconnected`.

## Реализация в исходниках

- [modules/webrtc/webrtc_multiplayer_peer.cpp](../source/modules/8f3172c8f29ab2.html)
- [modules/webrtc/webrtc_multiplayer_peer.h](../source/modules/a95661afeb6de7.html)
