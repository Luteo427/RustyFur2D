# TileSetSource

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TileSetSource.xml)

Предоставляет набор плиток для ресурса [TileSet](type-TileSet.md).

Предоставляет набор тайлов для ресурса [TileSet](type-TileSet.md).
Тайлы в источнике индексируются двумя идентификаторами: координат (типа Vector2i) и альтернативного тайла (типа int), названными в соответствии с их использованием в классе [TileSetAtlasSource](type-TileSetAtlasSource.md).
В зависимости от типа источника TileSet, эти идентификаторы могут иметь ограничения на свои значения, поэтому базовый класс [TileSetSource](type-TileSetSource.md) предоставляет только геттеры для них.
Вы можете перебирать все тайлы, предоставляемые TileSetSource, сначала перебирая идентификаторы координат с помощью `get_tiles_count` и `get_tile_id`, а затем альтернативные идентификаторы с помощью `get_alternative_tiles_count` и `get_alternative_tile_id`.
**Предупреждение:** [TileSetSource](type-TileSetSource.md) можно добавить только в один TileSet одновременно. Вызов `TileSet.add_source` для второго TileSet удалит источник из первого.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-3b5d31c599b50c"></a>

### `get_alternative_tile_id(atlas_coords: Vector2i, index: int) → int`

Модификаторы `const`

Возвращает альтернативный идентификатор для тайла с идентификатором координат `atlas_coords` по индексу `index`.

<a id="entry-7794dae4359793"></a>

### `get_alternative_tiles_count(atlas_coords: Vector2i) → int`

Модификаторы `const`

Возвращает количество альтернативных тайлов для идентификатора координат `atlas_coords`.
Для [TileSetAtlasSource](type-TileSetAtlasSource.md) всегда возвращается не менее 1, так как базоваый тайл с идентификатором 0 всегда является частью списка альтернатив.
Возвращает -1, если тайла по заданным координатами нет.

<a id="entry-8aeae051b12885"></a>

### `get_tile_id(index: int) → Vector2i`

Модификаторы `const`

Возвращает идентификатор координат тайла с индексом `index`.

<a id="entry-74af7229ababd1"></a>

### `get_tiles_count() → int`

Модификаторы `const`

Возвращает количество тайлов, определенных в этом источнике атласа (не включая альтернативные тайлы).

<a id="entry-9e73b911527987"></a>

### `has_alternative_tile(atlas_coords: Vector2i, alternative_tile: int) → bool`

Модификаторы `const`

Возвращает, имеет ли базовый тайл по координатам `atlas_coords` альтернативу с идентификатором `alternative_tile`.

<a id="entry-649816bf86c419"></a>

### `has_tile(atlas_coords: Vector2i) → bool`

Модификаторы `const`

Возвращает, есть ли в этом атласе тайл с идентификатором координат `atlas_coords`.

## Реализация в исходниках

- [scene/resources/2d/tile_set.cpp](../source/scene/2f880a9dc947a7.html)
- [scene/resources/2d/tile_set.h](../source/scene/0ac14a6474f663.html)
