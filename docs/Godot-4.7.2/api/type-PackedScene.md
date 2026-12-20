# PackedScene

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PackedScene.xml)

Абстракция сериализованной сцены.

Упрощенный интерфейс к файлу сцены. Предоставляет доступ к операциям и проверкам, которые могут быть выполнены над самим ресурсом сцены.
Может использоваться для сохранения узла в файл. При сохранении узел, а также все узлы, которыми он владеет, сохраняются (см. свойство `Node.owner`).
**Примечание:** Узел не обязательно должен владеть собой.
**Пример:** Загрузка сохраненной сцены:



```gdscript
# Используйте load() вместо preload(), если путь неизвестен во время компиляции.
var scene = preload("res://scene.tscn").instantiate()
# Добавьте узел как дочерний узел узла, к которому прикреплен скрипт.
add_child(scene)
```




```csharp
// В C# нет предварительной загрузки, поэтому вам всегда придется использовать ResourceLoader.Load<PackedScene>().
var scene = ResourceLoader.Load<PackedScene>("res://scene.tscn").Instantiate();
// Добавьте узел как дочерний узел узла, к которому прикреплен скрипт.
AddChild(scene);
```



**Пример:** Сохраните узел с разными владельцами. Следующий пример создает 3 объекта: [Node2D](type-Node2D.md) (`node`), [RigidBody2D](type-RigidBody2D.md) (`body`) и [CollisionObject2D](type-CollisionObject2D.md) (`collision`). `collision` является дочерним элементом `body`, который является дочерним элементом `node`. Только `body` принадлежит `node`, и `pack` сохранит только эти два узла, но не `collision`.



```gdscript
# Создайте объекты.
var node = Node2D.new()
var body = RigidBody2D.new()
var collision = CollisionShape2D.new()

# Создайте иерархию объектов.
body.add_child(collision)
node.add_child(body)

# Измените владельца `body`, но не `collision`.
body.owner = node
var scene = PackedScene.new()

# Теперь упакованы только `node` и `body`.
var result = scene.pack(node)
if result == OK:
	var error = ResourceSaver.save(scene, "res://path/name.tscn")  # Или "user://..."
	if error != OK:
		push_error("Произошла ошибка при сохранении сцены на диск.")
```




```csharp
// Создайте объекты.
var node = new Node2D();
var body = new RigidBody2D();
var collision = new CollisionShape2D();

// Создайте иерархию объектов.
body.AddChild(collision);
node.AddChild(body);

// Измените владельца `body`, но не `collision`.
body.Owner = node;
var scene = new PackedScene();

// Теперь упакованы только `node` и `body`.
Error result = scene.Pack(node);
if (result == Error.Ok)
{
	Error error = ResourceSaver.Save(scene, "res://path/name.tscn"); // Или "user://..."
	if (error != Error.Ok)
	{
		GD.PushError("Произошла ошибка при сохранении сцены на диск.");
	}
}
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [2D Role Playing Game (RPG) Demo](https://godotengine.org/asset-library/asset/2729)

## Методы

<a id="entry-80180a4a3690b0"></a>

### `can_instantiate() → bool`

[packed_scene.cpp, строка 2503](../source/scene/ce1be91d9fd714.html#f81)

Модификаторы `const`

Возвращает `true`, если файл сцены содержит узлы.

<a id="entry-435594a483f22c"></a>

### `get_state() → SceneState`

[packed_scene.cpp, строка 2596](../source/scene/ce1be91d9fd714.html#f86)

Модификаторы `const`

Возвращает [SceneState](type-SceneState.md), представляющий содержимое файла сцены.

<a id="entry-26b809969b440c"></a>

### `instantiate(edit_state: int = 0) → Node`

[packed_scene.cpp, строка 2507](../source/scene/ce1be91d9fd714.html#f82)

Модификаторы `const` · keywords `create, make, spawn, new`

Аргумент `edit_state` · Перечисление `PackedScene.GenEditState`

Создает экземпляр иерархии узлов сцены. Запускает создание дочерних экземпляров сцен. Запускает уведомление `Node.NOTIFICATION_SCENE_INSTANTIATED` на корневом узле.

<a id="entry-222b1bc19a4a78"></a>

### `pack(path: Node) → int`

[packed_scene.cpp, строка 2473](../source/scene/ce1be91d9fd714.html#f78)

Перечисление результата `Error`

Упаковывает узел `path` и все принадлежащие ему подузлы в этот [PackedScene](type-PackedScene.md). Все существующие данные будут очищены. См. `Node.owner`.

## Константы и перечисления

<a id="entry-2ac5163e18b97c"></a>

### `GEN_EDIT_STATE_DISABLED`

Значение `0` · Перечисление `GenEditState`

При передаче в `instantiate` блокирует редактирование состояния сцены.

<a id="entry-794b09c97a84d1"></a>

### `GEN_EDIT_STATE_INSTANCE`

Значение `1` · Перечисление `GenEditState`

Если передано в `instantiate`, предоставляет локальные ресурсы сцены локальной сцене.
**Примечание:** Доступно только в сборках редактора.

<a id="entry-33448524532a4e"></a>

### `GEN_EDIT_STATE_MAIN`

Значение `2` · Перечисление `GenEditState`

Если передано в `instantiate`, предоставляет локальные ресурсы сцены локальной сцене. Только основная сцена должна получать основное состояние редактирования.
**Примечание:** Доступно только в сборках редактора.

<a id="entry-a2eac8c1de3521"></a>

### `GEN_EDIT_STATE_MAIN_INHERITED`

Значение `3` · Перечисление `GenEditState`

Это похоже на `GEN_EDIT_STATE_MAIN`, но для случая, когда сцена создается как основа для другой.
**Примечание:** Доступно только в сборках редактора.

## Реализация в исходниках

- [scene/resources/packed_scene.cpp](../source/scene/ce1be91d9fd714.html)
- [scene/resources/packed_scene.h](../source/scene/c6cd3349ed3a7e.html)
