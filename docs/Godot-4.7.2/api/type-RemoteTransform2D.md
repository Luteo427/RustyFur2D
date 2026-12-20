# RemoteTransform2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RemoteTransform2D.xml)

RemoteTransform2D помещает свой собственный [Transform2D](type-Transform2D.md) в другой производный узел [Node2D](type-Node2D.md) в сцене.

RemoteTransform2D помещает свой собственный [Transform2D](type-Transform2D.md) в другой производный узел [Node2D](type-Node2D.md) (называемый удаленным узлом) в сцене.
Его можно настроить на обновление положения, поворота и/или масштаба другого узла. Он может использовать как глобальные, так и локальные координаты.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-604b545b4c7ab9"></a>

### `force_update_cache() → void`

[remote_transform_2d.cpp, строка 211](../source/scene/9a000c01d3e759.html#f13)

[RemoteTransform2D](type-RemoteTransform2D.md) кэширует удаленный узел. Он может не заметить, если удаленный узел исчезнет; `force_update_cache` заставляет его обновить кэш снова.

## Свойства

<a id="entry-fa89fe905a7138"></a>

### `remote_path`

Тип `NodePath` · Запись `set_remote_node` · Чтение `get_remote_node` · По умолчанию `NodePath("")`

[NodePath](type-NodePath.md) к удаленному узлу относительно положения RemoteTransform2D на сцене.

<a id="entry-b38aa0e7d36100"></a>

### `update_position`

Тип `bool` · Запись `set_update_position` · Чтение `get_update_position` · По умолчанию `true`

Если `true`, позиция удаленного узла обновляется.

<a id="entry-d9c99d8f42cb27"></a>

### `update_rotation`

Тип `bool` · Запись `set_update_rotation` · Чтение `get_update_rotation` · По умолчанию `true`

Если `true`, вращение удаленного узла обновляется.

<a id="entry-9b51c183716a10"></a>

### `update_scale`

Тип `bool` · Запись `set_update_scale` · Чтение `get_update_scale` · По умолчанию `true`

Если `true`, масштаб удаленного узла обновляется.

<a id="entry-c101c7d2456017"></a>

### `use_global_coordinates`

Тип `bool` · Запись `set_use_global_coordinates` · Чтение `get_use_global_coordinates` · По умолчанию `true`

Если `true`, используются глобальные координаты. Если `false`, используются локальные координаты.

## Дополнительные методы в дампе Windows

<a id="entry-0a8ea4bde69783"></a>

### `set_remote_node(path: NodePath) → void`

[remote_transform_2d.cpp, строка 142](../source/scene/9a000c01d3e759.html#f3)

Записывает значение свойства `remote_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4cb9b34ac1dc47"></a>

### `get_remote_node() → NodePath`

[remote_transform_2d.cpp, строка 156](../source/scene/9a000c01d3e759.html#f4)

Возвращает значение свойства `remote_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f3925310ce60f2"></a>

### `set_use_global_coordinates(use_global_coordinates: bool) → void`

[remote_transform_2d.cpp, строка 160](../source/scene/9a000c01d3e759.html#f5)

Записывает значение свойства `use_global_coordinates`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f85b5c53e2e1b9"></a>

### `get_use_global_coordinates() → bool`

[remote_transform_2d.cpp, строка 171](../source/scene/9a000c01d3e759.html#f6)

Возвращает значение свойства `use_global_coordinates`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-23fb1d6c77e641"></a>

### `set_update_position(update_remote_position: bool) → void`

[remote_transform_2d.cpp, строка 175](../source/scene/9a000c01d3e759.html#f7)

Записывает значение свойства `update_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4fc28429386ea5"></a>

### `get_update_position() → bool`

[remote_transform_2d.cpp, строка 183](../source/scene/9a000c01d3e759.html#f8)

Возвращает значение свойства `update_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-66d9889061aa16"></a>

### `set_update_rotation(update_remote_rotation: bool) → void`

[remote_transform_2d.cpp, строка 187](../source/scene/9a000c01d3e759.html#f9)

Записывает значение свойства `update_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4b290e41abdfb0"></a>

### `get_update_rotation() → bool`

[remote_transform_2d.cpp, строка 195](../source/scene/9a000c01d3e759.html#f10)

Возвращает значение свойства `update_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-52e9605e03ff8c"></a>

### `set_update_scale(update_remote_scale: bool) → void`

[remote_transform_2d.cpp, строка 199](../source/scene/9a000c01d3e759.html#f11)

Записывает значение свойства `update_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b73822a07629fd"></a>

### `get_update_scale() → bool`

[remote_transform_2d.cpp, строка 207](../source/scene/9a000c01d3e759.html#f12)

Возвращает значение свойства `update_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/remote_transform_2d.cpp](../source/scene/9a000c01d3e759.html)
