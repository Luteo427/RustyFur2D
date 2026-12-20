# World2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/World2D.xml)

Ресурс, содержащий все компоненты двухмерного мира, такие как холст (canvas) и физическое пространство.

Класс, в котором есть все, что относится к 2D-миру: физическое пространство, холст и звуковое пространство. 2D-узлы регистрируют свои ресурсы в текущем 2D-мире.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Ray-casting](../manual/tutorials/physics/ray-casting.html)

## Свойства

<a id="entry-d3ccb3c6a1bb55"></a>

### `canvas`

Тип `RID` · Чтение `get_canvas`

[RID](type-RID.md) ресурса холста этого мира. Используется [RenderingServer](type-RenderingServer.md) для 2D-рисования.

<a id="entry-e5979f0977ed05"></a>

### `direct_space_state`

Тип `PhysicsDirectSpaceState2D` · Чтение `get_direct_space_state`

Прямой доступ к физическому 2D-пространству мира. Используется для запроса текущих и потенциальных столкновений. При использовании многопоточной физики доступ ограничен `Node._physics_process` в основном потоке.

<a id="entry-cbac015e036ec1"></a>

### `navigation_map`

Тип `RID` · Чтение `get_navigation_map`

[RID](type-RID.md) навигационной карты этого мира. Используется [NavigationServer2D](type-NavigationServer2D.md).

<a id="entry-9cc6c9fa5bbd2f"></a>

### `space`

Тип `RID` · Чтение `get_space`

[RID](type-RID.md) ресурса физического пространства этого мира. Используется [PhysicsServer2D](type-PhysicsServer2D.md) для 2D-физики, рассматривая его и как пространство, и как область.

## Дополнительные методы в дампе Windows

<a id="entry-343618ec69996d"></a>

### `get_canvas() → RID`

[world_2d.cpp, строка 42](../source/scene/b6fefface1e847.html#f0)

Возвращает значение свойства `canvas`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-612799525c718b"></a>

### `get_navigation_map() → RID`

[world_2d.cpp, строка 47](../source/scene/b6fefface1e847.html#f1)

Возвращает значение свойства `navigation_map`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f943b94405f2af"></a>

### `get_space() → RID`

[world_2d.cpp, строка 62](../source/scene/b6fefface1e847.html#f2)

Возвращает значение свойства `space`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dbc540e7148d9c"></a>

### `get_direct_space_state() → PhysicsDirectSpaceState2D`

[world_2d.cpp, строка 74](../source/scene/b6fefface1e847.html#f3)

Возвращает значение свойства `direct_space_state`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/resources/world_2d.cpp](../source/scene/b6fefface1e847.html)
- [scene/resources/world_2d.h](../source/scene/401fe5486e156f.html)
