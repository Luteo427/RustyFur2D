# MultiplayerAPIExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [MultiplayerAPI](type-MultiplayerAPI.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MultiplayerAPIExtension.xml)

Базовый класс, используемый для расширения [MultiplayerAPI](type-MultiplayerAPI.md).

Этот класс можно использовать для расширения или замены реализации по умолчанию [MultiplayerAPI](type-MultiplayerAPI.md) с помощью скрипта или расширений.
Следующий пример расширяет реализацию по умолчанию ([SceneMultiplayer](type-SceneMultiplayer.md)), регистрируя каждый выполненный RPC и каждый объект, настроенный для репликации.



```gdscript
extends MultiplayerAPIExtension
class_name LogMultiplayer

# Мы хотим расширить стандартный SceneMultiplayer.
var base_multiplayer = SceneMultiplayer.new()

func _init():
	# Просто пропускаются базовые сигналы (скопированные в var, чтобы избежать циклических ссылок)
	var cts = connected_to_server
	var cf = connection_failed
	var sd = server_disconnected
	var pc = peer_connected
	var pd = peer_disconnected
	base_multiplayer.connected_to_server.connect(func(): cts.emit())
	base_multiplayer.connection_failed.connect(func(): cf.emit())
	base_multiplayer.server_disconnected.connect(func(): sd.emit())
	base_multiplayer.peer_connected.connect(func(id): pc.emit(id))
	base_multiplayer.peer_disconnected.connect(func(id): pd.emit(id))

func _poll():
	return base_multiplayer.poll()

# Регистрируйте выполняемые RPC-запросы и пересылайте их в многопользовательскую игру по умолчанию.
func _rpc(peer: int, object: Object, method: StringName, args: Array) -> Error:
	print("Получил RPC для %d: %s::%s(%s)" % [peer, object, method, args])
	return base_multiplayer.rpc(peer, object, method, args)

# Добавление конфигурации журнала. Например, корневой путь (nullptr, NodePath), репликация (Node, Spawner|Synchronizer), пользовательский.
func _object_configuration_add(object, config: Variant) -> Error:
	if config is MultiplayerSynchronizer:
		print("Добавление конфигурации синхронизации для %s. Синхронизатор: %s" % [object, config])
	elif config is MultiplayerSpawner:
		print("Добавление узла %s в список появления. Spawner: %s" % [object, config])
	return base_multiplayer.object_configuration_add(object, config)

# Удаление конфигурации журнала. Например, корневой путь (nullptr, NodePath), репликация (Node, Spawner|Synchronizer), настраиваемый.
func _object_configuration_remove(object, config: Variant) -> Error:
	if config is MultiplayerSynchronizer:
		print("Удаление конфигурации синхронизации для %s. Синхронизатор: %s" % [object, config])
	elif config is MultiplayerSpawner:
		print("Удаление узла %s из списка появления. Spawner: %s" % [object, config])
	return base_multiplayer.object_configuration_remove(object, config)

# Они могут быть необязательными, но в нашем случае мы хотим расширить SceneMultiplayer, поэтому пересылаем все.
func _set_multiplayer_peer(p_peer: MultiplayerPeer):
	base_multiplayer.multiplayer_peer = p_peer

func _get_multiplayer_peer() -> MultiplayerPeer:
	return base_multiplayer.multiplayer_peer

func _get_unique_id() -> int:
	return base_multiplayer.get_unique_id()

func _get_remote_sender_id() -> int:
	return base_multiplayer.get_remote_sender_id()

func _get_peer_ids() -> PackedInt32Array:
	return base_multiplayer.get_peers()
```



Затем в вашей основной сцене или в автозагрузке вызовите `SceneTree.set_multiplayer`, чтобы начать использовать ваш пользовательский [MultiplayerAPI](type-MultiplayerAPI.md):



```gdscript
# autoload.gd
func _enter_tree():
	# Устанавливает наш пользовательский многопользовательский режим в качестве основного в SceneTree.
	get_tree().set_multiplayer(LogMultiplayer.new())
```



Собственные расширения могут также использовать метод `MultiplayerAPI.set_default_interface` во время инициализации, чтобы настроить себя в качестве реализации по умолчанию.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-fa50585a065457"></a>

### `_get_multiplayer_peer() → MultiplayerPeer`

Модификаторы `virtual`

Вызывается при извлечении `MultiplayerAPI.multiplayer_peer`.

<a id="entry-96cf8152e26a1f"></a>

### `_get_peer_ids() → PackedInt32Array`

Модификаторы `virtual const`

Обратный вызов для `MultiplayerAPI.get_peers`.

<a id="entry-af300c576589fc"></a>

### `_get_remote_sender_id() → int`

Модификаторы `virtual const`

Обратный вызов для `MultiplayerAPI.get_remote_sender_id`.

<a id="entry-25f0edd0d89409"></a>

### `_get_unique_id() → int`

Модификаторы `virtual const`

Обратный вызов для `MultiplayerAPI.get_unique_id`.

<a id="entry-4caa6882ec0b2a"></a>

### `_object_configuration_add(object: Object, configuration: Variant) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Обратный вызов для `MultiplayerAPI.object_configuration_add`.

<a id="entry-bb454d5b17041d"></a>

### `_object_configuration_remove(object: Object, configuration: Variant) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Обратный вызов для `MultiplayerAPI.object_configuration_remove`.

<a id="entry-b90093b14143fd"></a>

### `_poll() → int`

Модификаторы `virtual`

Перечисление результата `Error`

Обратный вызов для `MultiplayerAPI.poll`.

<a id="entry-7d393d511bf523"></a>

### `_rpc(peer: int, object: Object, method: StringName, args: Array) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Обратный вызов для `MultiplayerAPI.rpc`.

<a id="entry-0fa21a02d457e1"></a>

### `_set_multiplayer_peer(multiplayer_peer: MultiplayerPeer) → void`

Модификаторы `virtual`

Вызывается, когда установлен `MultiplayerAPI.multiplayer_peer`.

## Реализация в исходниках

- [scene/main/multiplayer_api.cpp](../source/scene/f4b4881dfd0ad2.html)
