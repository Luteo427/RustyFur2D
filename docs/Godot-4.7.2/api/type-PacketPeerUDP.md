# PacketPeerUDP

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PacketPeer](type-PacketPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PacketPeerUDP.xml)

Одноранговый UDP-пакет.

UDP-пакетный узел. Может использоваться для отправки и получения необработанных UDP-пакетов, а также [Variant](type-Variant.md)-ы.
**Пример:** Отправка пакета:


```
var peer = PacketPeerUDP.new()

# При желании вы можете выбрать локальный порт, используемый для отправки пакета.
peer.bind(4444)

peer.set_dest_address("1.1.1.1", 4433)
peer.put_packet("hello".to_utf8_buffer())
```


**Пример:** Прослушивание пакетов:


```
var peer

func _ready():
	peer = PacketPeerUDP.new()
	peer.bind(4433)


func _process(_delta):
	if peer.get_available_packet_count() > 0:
		var array_bytes = peer.get_packet()
		var packet_string = array_bytes.get_string_from_ascii()
		print("Received message: ", packet_string)
```


**Примечание:** При экспорте в Android убедитесь, что в настройках экспорта Android включено разрешение `INTERNET` перед экспортом проекта или использованием развертывания в один клик. В противном случае сетевое взаимодействие любого рода будет заблокировано Android.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-1b1d1319c82358"></a>

### `bind(port: int, bind_address: String = "*", recv_buf_size: int = 65536) → int`

[packet_peer_udp.cpp, строка 177](../source/core/efcd9c919c61fe.html#f10)

Перечисление результата `Error`

Связывает этот [PacketPeerUDP](type-PacketPeerUDP.md) с указанным `port` и `bind_address` с размером буфера `recv_buf_size`, что позволяет ему принимать входящие пакеты.
Если `bind_address` установлен на `"*"` (по умолчанию), одноранговый узел будет привязан ко всем доступным адресам (как IPv4, так и IPv6).
Если `bind_address` установлен на `"0.0.0.0"` (для IPv4) или `"::"` (для IPv6), одноранговый узел будет привязан ко всем доступным адресам, соответствующим этому типу IP.
Если `bind_address` установлен на любой допустимый адрес (например, `"192.168.1.101"`, `"::1"` и т. д.), одноранговый узел будет привязан только к интерфейсу с этим адресом (или потерпит неудачу, если интерфейс с указанным адресом не существует).

<a id="entry-fe80cff670de5a"></a>

### `close() → void`

[packet_peer_udp.cpp, строка 266](../source/core/efcd9c919c61fe.html#f15)

Закрывает базовый UDP-сокет [PacketPeerUDP](type-PacketPeerUDP.md).

<a id="entry-ced27eb5d48f49"></a>

### `connect_to_host(host: String, port: int) → int`

[packet_peer_udp.cpp, строка 226](../source/core/efcd9c919c61fe.html#f13)

Перечисление результата `Error`

Вызов этого метода подключает этот одноранговый узел UDP к заданной паре `host`/`port`. UDP на самом деле не требует установления соединения, поэтому эта опция означает только то, что входящие пакеты с разных адресов автоматически отбрасываются, а исходящие пакеты всегда отправляются на подключенный адрес (будущие вызовы `set_dest_address` не разрешены). Этот метод не отправляет никаких данных удаленному одноранговому узлу, для этого используйте `PacketPeer.put_var` или `PacketPeer.put_packet`, как обычно. См. также [UDPServer](type-UDPServer.md).
**Примечание:** Подключение к удаленному одноранговому узлу не помогает защититься от вредоносных атак, таких как подмена IP-адреса и т. д. Подумайте об использовании метода шифрования, такого как TLS или DTLS, если вы чувствуете, что ваше приложение передает конфиденциальную информацию.

<a id="entry-5cbe4b138d9b2d"></a>

### `get_local_port() → int`

[packet_peer_udp.cpp, строка 350](../source/core/efcd9c919c61fe.html#f22)

Модификаторы `const`

Возвращает локальный порт, к которому привязан данный одноранговый узел.

<a id="entry-c9ea15ad9617c6"></a>

### `get_packet_ip() → String`

Модификаторы `const`

Возвращает IP-адрес удаленного узла, отправившего последний пакет (который был получен с помощью `PacketPeer.get_packet` или `PacketPeer.get_var`).

<a id="entry-301d265f3c2b3a"></a>

### `get_packet_port() → int`

[packet_peer_udp.cpp, строка 346](../source/core/efcd9c919c61fe.html#f21)

Модификаторы `const`

Возвращает порт удаленного узла, отправившего последний пакет (который был получен с помощью `PacketPeer.get_packet` или `PacketPeer.get_var`).

<a id="entry-128bba1cf3b97c"></a>

### `is_bound() → bool`

[packet_peer_udp.cpp, строка 338](../source/core/efcd9c919c61fe.html#f19)

Модификаторы `const`

Возвращает, привязан ли этот [PacketPeerUDP](type-PacketPeerUDP.md) к адресу и может ли он принимать пакеты.

<a id="entry-a329d449400ac9"></a>

### `is_socket_connected() → bool`

[packet_peer_udp.cpp, строка 262](../source/core/efcd9c919c61fe.html#f14)

Модификаторы `const`

Возвращает `true`, если сокет UDP открыт и подключен к удаленному адресу. См. `connect_to_host`.

<a id="entry-235c3a64f0a60b"></a>

### `join_multicast_group(multicast_address: String, interface_name: String) → int`

[packet_peer_udp.cpp, строка 49](../source/core/efcd9c919c61fe.html#f2)

Перечисление результата `Error`

Присоединяется к группе многоадресной рассылки, указанной `multicast_address`, используя интерфейс, идентифицированный `interface_name`.
Вы можете присоединиться к той же группе многоадресной рассылки с несколькими интерфейсами. Используйте `IP.get_local_interfaces`, чтобы узнать, какие из них доступны.
**Примечание:** Для работы многоадресной рассылки некоторым устройствам Android может потребоваться разрешение `CHANGE_WIFI_MULTICAST_STATE`.

<a id="entry-599d190a331bf5"></a>

### `leave_multicast_group(multicast_address: String, interface_name: String) → int`

[packet_peer_udp.cpp, строка 64](../source/core/efcd9c919c61fe.html#f3)

Перечисление результата `Error`

Удаляет интерфейс, идентифицированный `interface_name`, из группы многоадресной рассылки, указанной `multicast_address`.

<a id="entry-bc9b0d325bd352"></a>

### `set_broadcast_enabled(enabled: bool) → void`

[packet_peer_udp.cpp, строка 41](../source/core/efcd9c919c61fe.html#f1)

Включите или отключите отправку широковещательных пакетов (например, `set_dest_address("255.255.255.255", 4343)`. Эта опция отключена по умолчанию.
**Примечание:** Для некоторых устройств Android может потребоваться разрешение `CHANGE_WIFI_MULTICAST_STATE` и включение этой опции для приема широковещательных пакетов.

<a id="entry-371cbe650a417f"></a>

### `set_dest_address(host: String, port: int) → int`

[packet_peer_udp.cpp, строка 356](../source/core/efcd9c919c61fe.html#f23)

Перечисление результата `Error`

Устанавливает адрес назначения и порт для отправки пакетов и переменных. Имя хоста будет разрешено с помощью DNS, если необходимо.
**Примечание:** `set_broadcast_enabled` должен быть включен перед отправкой пакетов на широковещательный адрес (например, `255.255.255.255`).

<a id="entry-c63ae65b28e1e9"></a>

### `wait() → int`

[packet_peer_udp.cpp, строка 279](../source/core/efcd9c919c61fe.html#f16)

Перечисление результата `Error`

Ожидает прибытия пакета на привязанный адрес. См. `bind`.
**Примечание:** `wait` не может быть прерван после вызова. Это можно обойти, разрешив другой стороне отправить определенный пакет «пилюли смерти», например:



```gdscript
socket = PacketPeerUDP.new()
# Server
socket.set_dest_address("127.0.0.1", 789)
socket.put_packet("Time to stop".to_ascii_buffer())

# Client
while socket.wait() == OK:
	var data = socket.get_packet().get_string_from_ascii()
	if data == "Time to stop":
		return
```




```csharp
var socket = new PacketPeerUdp();
// Server
socket.SetDestAddress("127.0.0.1", 789);
socket.PutPacket("Time to stop".ToAsciiBuffer());

// Client
while (socket.Wait() == OK)
{
	string data = socket.GetPacket().GetStringFromASCII();
	if (data == "Time to stop")
	{
		return;
	}
}
```

## Реализация в исходниках

- [core/io/packet_peer_udp.cpp](../source/core/efcd9c919c61fe.html)
