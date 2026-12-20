# UDPServer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/UDPServer.xml)

Вспомогательный класс для реализации UDP-сервера.

Простой сервер, который открывает сокет UDP и возвращает подключенный [PacketPeerUDP](type-PacketPeerUDP.md) при получении новых пакетов. См. также `PacketPeerUDP.connect_to_host`.
После запуска сервера (`listen`) вам нужно будет `poll` его через регулярные интервалы (например, внутри `Node._process`), чтобы он обрабатывал новые пакеты, доставляя их в соответствующий [PacketPeerUDP](type-PacketPeerUDP.md) и принимая новые соединения.
Ниже приведен небольшой пример того, как его можно использовать:



```gdscript
# server_node.gd
class_name ServerNode
extends Node

var server = UDPServer.new()
var peers = []

func _ready():
	server.listen(4242)

func _process(delta):
	server.poll() # Важный!
	if server.is_connection_available():
		var peer = server.take_connection()
		var packet = peer.get_packet()
		print("Accepted peer: %s:%s" % [peer.get_packet_ip(), peer.get_packet_port()])
		print("Received data: %s" % [packet.get_string_from_utf8()])
		# Ответьте, чтобы он знал, что мы получили сообщение.
		peer.put_packet(packet)
		# Сохраните ссылку, чтобы мы могли продолжать связываться с удаленным партнером.
		peers.append(peer)

	for i in range(0, peers.size()):
		pass # Сделайте что-нибудь с подключенными пирами.
```




```csharp
// ServerNode.cs
using Godot;
using System.Collections.Generic;

public partial class ServerNode : Node
{
	private UdpServer _server = new UdpServer();
	private List<PacketPeerUdp> _peers  = new List<PacketPeerUdp>();

	public override void _Ready()
	{
		_server.Listen(4242);
	}

	public override void _Process(double delta)
	{
		_server.Poll(); // Важный!
		if (_server.IsConnectionAvailable())
		{
			PacketPeerUdp peer = _server.TakeConnection();
			byte[] packet = peer.GetPacket();
			GD.Print($"Accepted Peer: {peer.GetPacketIP()}:{peer.GetPacketPort()}");
			GD.Print($"Received Data: {packet.GetStringFromUtf8()}");
			// Ответьте, чтобы он знал, что мы получили сообщение.
			peer.PutPacket(packet);
			// Сохраните ссылку, чтобы мы могли продолжать связываться с удаленным партнером.
			_peers.Add(peer);
		}
		foreach (var peer in _peers)
		{
			// Сделайте что-нибудь с подключенными пирами.
		}
	}
}
```






```gdscript
# client_node.gd
class_name ClientNode
extends Node

var udp = PacketPeerUDP.new()
var connected = false

func _ready():
	udp.connect_to_host("127.0.0.1", 4242)

func _process(delta):
	if !connected:
		# Попробуйте связаться с сервером
		udp.put_packet("The answer is... 42!".to_utf8_buffer())
	if udp.get_available_packet_count() > 0:
		print("Connected: %s" % udp.get_packet().get_string_from_utf8())
		connected = true
```




```csharp
// ClientNode.cs
using Godot;

public partial class ClientNode : Node
{
	private PacketPeerUdp _udp = new PacketPeerUdp();
	private bool _connected = false;

	public override void _Ready()
	{
		_udp.ConnectToHost("127.0.0.1", 4242);
	}

	public override void _Process(double delta)
	{
		if (!_connected)
		{
			// Попробуйте связаться с сервером
			_udp.PutPacket("The Answer Is..42!".ToUtf8Buffer());
		}
		if (_udp.GetAvailablePacketCount() > 0)
		{
			GD.Print($"Connected: {_udp.GetPacket().GetStringFromUtf8()}");
			_connected = true;
		}
	}
}
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-5cbe4b138d9b2d"></a>

### `get_local_port() → int`

[udp_server.cpp, строка 132](../source/core/4f3ed5a929ee9f.html#f3)

Модификаторы `const`

Возвращает локальный порт, который прослушивает этот сервер.

<a id="entry-56221bca7b9c3f"></a>

### `is_connection_available() → bool`

[udp_server.cpp, строка 144](../source/core/4f3ed5a929ee9f.html#f5)

Модификаторы `const`

Возвращает `true`, если на сокете был получен пакет с новой комбинацией адреса/порта.

<a id="entry-3464be3da4ac19"></a>

### `is_listening() → bool`

[udp_server.cpp, строка 138](../source/core/4f3ed5a929ee9f.html#f4)

Модификаторы `const`

Возвращает `true`, если сокет открыт и прослушивает порт.

<a id="entry-a1597781085a1d"></a>

### `listen(port: int, bind_address: String = "*") → int`

[udp_server.cpp, строка 102](../source/core/4f3ed5a929ee9f.html#f2)

Перечисление результата `Error`

Запускает сервер, открывая сокет UDP, прослушивающий указанный `port`. Вы можете дополнительно указать `bind_address`, чтобы прослушивать только пакеты, отправленные на этот адрес. См. также `PacketPeerUDP.bind`.

<a id="entry-edd935a3a18edf"></a>

### `poll() → int`

[udp_server.cpp, строка 48](../source/core/4f3ed5a929ee9f.html#f1)

Перечисление результата `Error`

Вызывайте этот метод через регулярные интервалы (например, внутри `Node._process`) для обработки новых пакетов. Любой пакет из известной пары адрес/порт будет доставлен в соответствующий [PacketPeerUDP](type-PacketPeerUDP.md), тогда как любой пакет, полученный из неизвестной пары адрес/порт, будет добавлен как ожидающее соединение (см. `is_connection_available` и `take_connection`). Максимальное количество ожидающих соединений определяется через `max_pending_connections`.

<a id="entry-9e81009e2a0a63"></a>

### `stop() → void`

[udp_server.cpp, строка 193](../source/core/4f3ed5a929ee9f.html#f10)

Останавливает сервер, закрывая сокет UDP, если он открыт. Закроет все подключенные [PacketPeerUDP](type-PacketPeerUDP.md), принятые через `take_connection` (удаленные пиры не будут уведомлены).

<a id="entry-9bc66f5c5b0b3a"></a>

### `take_connection() → PacketPeerUDP`

[udp_server.cpp, строка 171](../source/core/4f3ed5a929ee9f.html#f8)

Возвращает первое ожидающее соединение (подключенное к соответствующему адресу/порту). Возвращает `null`, если новое соединение недоступно. См. также `is_connection_available`, `PacketPeerUDP.connect_to_host`.

## Свойства

<a id="entry-4fc7395d9d1384"></a>

### `max_pending_connections`

Тип `int` · Запись `set_max_pending_connections` · Чтение `get_max_pending_connections` · По умолчанию `16`

Определите максимальное количество ожидающих подключений, во время `poll`, любое новое ожидающее подключение, превышающее это значение, будет автоматически сброшено. Установка этого значения на `0` фактически предотвращает принятие любого нового ожидающего подключения (например, когда все ваши игроки подключились).

## Дополнительные методы в дампе Windows

<a id="entry-8dfabc71cdca18"></a>

### `set_max_pending_connections(max_pending_connections: int) → void`

[udp_server.cpp, строка 154](../source/core/4f3ed5a929ee9f.html#f6)

Записывает значение свойства `max_pending_connections`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d8b9204586a569"></a>

### `get_max_pending_connections() → int`

[udp_server.cpp, строка 167](../source/core/4f3ed5a929ee9f.html#f7)

Возвращает значение свойства `max_pending_connections`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/io/udp_server.cpp](../source/core/4f3ed5a929ee9f.html)
