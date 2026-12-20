# AnimationNodeBlendTree

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationRootNode](type-AnimationRootNode.md) → [AnimationNode](type-AnimationNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeBlendTree.xml)

Поддерево многих типов [AnimationNode](type-AnimationNode.md), используемых для сложных анимаций. Используется [AnimationTree](type-AnimationTree.md).

Этот узел анимации может содержать поддерево любых других узлов анимации, таких как [AnimationNodeTransition](type-AnimationNodeTransition.md), [AnimationNodeBlend2](type-AnimationNodeBlend2.md), [AnimationNodeBlend3](type-AnimationNodeBlend3.md), [AnimationNodeOneShot](type-AnimationNodeOneShot.md) и т. д. Это один из наиболее часто используемых корней узлов анимации.
Узел [AnimationNodeOutput](type-AnimationNodeOutput.md) с именем `output` создается по умолчанию.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)

## Методы

<a id="entry-86d41f43f3fb49"></a>

### `add_node(name: StringName, node: AnimationNode, position: Vector2 = Vector2(0, 0)) → void`

[animation_blend_tree.cpp, строка 1505](../source/scene/5f60b407f682f6.html#f130)

Добавляет [AnimationNode](type-AnimationNode.md) в указанную `position`. `name` используется для идентификации созданного подузла анимации в дальнейшем.

<a id="entry-b378c782616c88"></a>

### `connect_node(input_node: StringName, input_index: int, output_node: StringName) → void`

[animation_blend_tree.cpp, строка 1612](../source/scene/5f60b407f682f6.html#f139)

Подключает выход [AnimationNode](type-AnimationNode.md) в качестве входа для другого [AnimationNode](type-AnimationNode.md) к порту входа, указанному `input_index`.

<a id="entry-bc3580da65b2f1"></a>

### `disconnect_node(input_node: StringName, input_index: int) → void`

[animation_blend_tree.cpp, строка 1634](../source/scene/5f60b407f682f6.html#f140)

Отключает узел анимации, подключенный к указанному входу.

<a id="entry-e4afc34cbed348"></a>

### `get_node(name: StringName) → AnimationNode`

[animation_blend_tree.cpp, строка 1524](../source/scene/5f60b407f682f6.html#f131)

Модификаторы `const`

Возвращает узел поданимации с указанным `name`.

<a id="entry-cfa9b29513953c"></a>

### `get_node_list() → StringName[]`

[animation_blend_tree.cpp, строка 1708](../source/scene/5f60b407f682f6.html#f145)

Модификаторы `const`

Возвращает список, содержащий имена всех узлов поданимации в этом дереве смешивания.

<a id="entry-e149a16fa34447"></a>

### `get_node_position(name: StringName) → Vector2`

[animation_blend_tree.cpp, строка 1535](../source/scene/5f60b407f682f6.html#f133)

Модификаторы `const`

Возвращает позицию узла поданимации с указанным `name`.

<a id="entry-68807f07df8f1f"></a>

### `has_node(name: StringName) → bool`

[animation_blend_tree.cpp, строка 1549](../source/scene/5f60b407f682f6.html#f135)

Модификаторы `const`

Возвращает `true`, если существует узел поданимации с указанным `name`.

<a id="entry-eda2188fa75012"></a>

### `remove_node(name: StringName) → void`

[animation_blend_tree.cpp, строка 1559](../source/scene/5f60b407f682f6.html#f137)

Удаляет подузел анимации.

<a id="entry-81e537638b2afc"></a>

### `rename_node(name: StringName, new_name: StringName) → void`

[animation_blend_tree.cpp, строка 1585](../source/scene/5f60b407f682f6.html#f138)

Изменяет имя подузла анимации.

<a id="entry-9ab3b685d93e69"></a>

### `set_node_position(name: StringName, position: Vector2) → void`

[animation_blend_tree.cpp, строка 1530](../source/scene/5f60b407f682f6.html#f132)

Изменяет положение узла поданимации.

## Свойства

<a id="entry-21e28328cfb774"></a>

### `graph_offset`

Тип `Vector2` · Запись `set_graph_offset` · Чтение `get_graph_offset` · По умолчанию `Vector2(0, 0)`

Глобальное смещение всех узлов поданимации.

## Сигналы

<a id="entry-0f687b4e1d0286"></a>

### `node_changed(node_name: StringName)`

Выдается при изменении информации входного порта.

## Константы и перечисления

<a id="entry-cfdb32e30a42ba"></a>

### `CONNECTION_OK`

Значение `0`

Соединение было успешно установлено.

<a id="entry-52228fe7b05e43"></a>

### `CONNECTION_ERROR_NO_INPUT`

Значение `1`

Входной узел — `null`.

<a id="entry-8f588fb65a8daf"></a>

### `CONNECTION_ERROR_NO_INPUT_INDEX`

Значение `2`

Указанный входной порт находится вне диапазона.

<a id="entry-759f9ac54ad085"></a>

### `CONNECTION_ERROR_NO_OUTPUT`

Значение `3`

Выходной узел — `null`.

<a id="entry-ee56533f85a8bd"></a>

### `CONNECTION_ERROR_SAME_NODE`

Значение `4`

Входные и выходные узлы одинаковы.

<a id="entry-067bd65d08714e"></a>

### `CONNECTION_ERROR_CONNECTION_EXISTS`

Значение `5`

Указанное соединение уже существует.

## Дополнительные методы в дампе Windows

<a id="entry-16151661dc487b"></a>

### `set_graph_offset(offset: Vector2) → void`

[animation_blend_tree.cpp, строка 1728](../source/scene/5f60b407f682f6.html#f147)

Записывает значение свойства `graph_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cc336707423c4e"></a>

### `get_graph_offset() → Vector2`

[animation_blend_tree.cpp, строка 1732](../source/scene/5f60b407f682f6.html#f148)

Возвращает значение свойства `graph_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/animation/animation_blend_tree.cpp](../source/scene/5f60b407f682f6.html)
