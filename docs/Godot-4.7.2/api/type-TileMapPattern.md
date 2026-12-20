# TileMapPattern

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TileMapPattern.xml)

Содержит шаблон, который можно скопировать или вставить в [TileMap](type-TileMap.md)-ы.

Этот ресурс содержит набор ячеек для пакетной обработки [TileMap](type-TileMap.md).
Узор всегда начинается с координат `(0, 0)` и не может содержать ячеек с отрицательными координатами.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-79709acb88c6fe"></a>

### `get_cell_alternative_tile(coords: Vector2i) → int`

[tile_set.cpp, строка 135](../source/scene/2f880a9dc947a7.html#f7)

Модификаторы `const`

Возвращает альтернативный идентификатор тайла ячейки с координатами `coords`.

<a id="entry-126beace93528d"></a>

### `get_cell_atlas_coords(coords: Vector2i) → Vector2i`

[tile_set.cpp, строка 129](../source/scene/2f880a9dc947a7.html#f6)

Модификаторы `const`

Возвращает идентификатор координат атласа тайла для ячейки по координатам `coords`.

<a id="entry-9c9895377a5abe"></a>

### `get_cell_source_id(coords: Vector2i) → int`

[tile_set.cpp, строка 123](../source/scene/2f880a9dc947a7.html#f5)

Модификаторы `const`

Возвращает идентификатор источника тайла для ячейки по координатам `coords`.

<a id="entry-d35ee42b7740da"></a>

### `get_size() → Vector2i`

[tile_set.cpp, строка 154](../source/scene/2f880a9dc947a7.html#f9)

Модификаторы `const`

Возвращает размер шаблона в ячейках.

<a id="entry-673fc4165736c1"></a>

### `get_used_cells() → Vector2i[]`

[tile_set.cpp, строка 141](../source/scene/2f880a9dc947a7.html#f8)

Модификаторы `const`

Возвращает список используемых координат ячеек в шаблоне.

<a id="entry-f7ab1a0f11ea38"></a>

### `has_cell(coords: Vector2i) → bool`

[tile_set.cpp, строка 106](../source/scene/2f880a9dc947a7.html#f3)

Модификаторы `const`

Возвращает, есть ли в шаблоне тайл с указанными координатами.

<a id="entry-f4f50df614f5fd"></a>

### `is_empty() → bool`

[tile_set.cpp, строка 170](../source/scene/2f880a9dc947a7.html#f11)

Модификаторы `const`

Возвращает, является ли шаблон пустым или нет.

<a id="entry-23a679b22dd21a"></a>

### `remove_cell(coords: Vector2i, update_size: bool) → void`

[tile_set.cpp, строка 110](../source/scene/2f880a9dc947a7.html#f4)

Удалить ячейку по указанным координатам.

<a id="entry-187c567ad57bf8"></a>

### `set_cell(coords: Vector2i, source_id: int = -1, atlas_coords: Vector2i = Vector2i(-1, -1), alternative_tile: int = -1) → void`

[tile_set.cpp, строка 98](../source/scene/2f880a9dc947a7.html#f2)

Устанавливает идентификаторы тайла для ячейки с координатами `coords`. См. `TileMap.set_cell`.

<a id="entry-e52f12e40ce346"></a>

### `set_size(size: Vector2i) → void`

[tile_set.cpp, строка 158](../source/scene/2f880a9dc947a7.html#f10)

Устанавливает размер узора.

## Реализация в исходниках

- [scene/resources/2d/tile_set.cpp](../source/scene/2f880a9dc947a7.html)
- [scene/resources/2d/tile_set.h](../source/scene/0ac14a6474f663.html)
