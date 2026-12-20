# TileSetScenesCollectionSource

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [TileSetSource](type-TileSetSource.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TileSetScenesCollectionSource.xml)

Предоставляет набор сцен в виде плиток для ресурса [TileSet](type-TileSet.md).

При размещении на [TileMapLayer](type-TileMapLayer.md) плитки из [TileSetScenesCollectionSource](type-TileSetScenesCollectionSource.md) автоматически создают экземпляр связанной сцены в позиции ячейки в TileMapLayer.
Сцены создаются как дочерние элементы [TileMapLayer](type-TileMapLayer.md) после того, как он попадает в дерево, в конце кадра (их создание откладывается). Если вы добавляете/удаляете плитку сцены в [TileMapLayer](type-TileMapLayer.md), которая уже находится внутри дерева, [TileMapLayer](type-TileMapLayer.md) автоматически создаст/освободит сцену соответствующим образом.
**Примечание:** Все плитки сцены занимают один слот плитки и вместо этого используют альтернативный идентификатор плитки для определения индекса сцены. `TileSetSource.get_tiles_count` всегда будет возвращать `1`. Используйте `get_scene_tiles_count` для получения количества сцен в [TileSetScenesCollectionSource](type-TileSetScenesCollectionSource.md).
Используйте этот код, если вы хотите найти путь сцены на заданном тайле в [TileMapLayer](type-TileMapLayer.md):



```gdscript
var source_id = tile_map_layer.get_cell_source_id(Vector2i(x, y))
if source_id > -1:
	var scene_source = tile_map_layer.tile_set.get_source(source_id)
	if scene_source is TileSetScenesCollectionSource:
		var alt_id = tile_map_layer.get_cell_alternative_tile(Vector2i(x, y))
		# The assigned PackedScene.
		var scene = scene_source.get_scene_tile_scene(alt_id)
```




```csharp
int sourceId = tileMapLayer.GetCellSourceId(new Vector2I(x, y));
if (sourceId > -1)
{
	TileSetSource source = tileMapLayer.TileSet.GetSource(sourceId);
	if (source is TileSetScenesCollectionSource sceneSource)
	{
		int altId = tileMapLayer.GetCellAlternativeTile(new Vector2I(x, y));
		// The assigned PackedScene.
		PackedScene scene = sceneSource.GetSceneTileScene(altId);
	}
}
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-5c430a99767972"></a>

### `create_scene_tile(packed_scene: PackedScene, id_override: int = -1) → int`

[tile_set.cpp, строка 5793](../source/scene/2f880a9dc947a7.html#f269)

Создает тайл на основе сцены из заданной сцены.
Возвращает новый сгенерированный уникальный идентификатор.

<a id="entry-887583c3a39876"></a>

### `get_next_scene_tile_id() → int`

[tile_set.cpp, строка 5879](../source/scene/2f880a9dc947a7.html#f276)

Модификаторы `const`

Возвращает идентификатор сцены, который вернет следующий вызов `create_scene_tile`.

<a id="entry-aab8d64d0532ca"></a>

### `get_scene_tile_display_placeholder(id: int) → bool`

[tile_set.cpp, строка 5865](../source/scene/2f880a9dc947a7.html#f274)

Модификаторы `const`

Возвращает, отображает ли тайл-сцена с идентификатором `id` заполнитель в редакторе.

<a id="entry-9c6ec3cce8707d"></a>

### `get_scene_tile_id(index: int) → int`

[tile_set.h, строка 834](../source/scene/0ac14a6474f663.html#f35)

Возвращает идентификатор фрагмента сцены для фрагмента сцены по адресу `index`.

<a id="entry-8133f9c6601f2d"></a>

### `get_scene_tile_scene(id: int) → PackedScene`

[tile_set.cpp, строка 5851](../source/scene/2f880a9dc947a7.html#f272)

Модификаторы `const`

Возвращает ресурс [PackedScene](type-PackedScene.md) тайла-сцены с `id`.

<a id="entry-dff80847c7793b"></a>

### `get_scene_tiles_count() → int`

[tile_set.h, строка 833](../source/scene/0ac14a6474f663.html#f34)

Возвращает количество плиток сцены, имеющихся в этом источнике TileSet.

<a id="entry-e9f82ac7e9a66e"></a>

### `has_scene_tile_id(id: int) → bool`

[tile_set.h, строка 835](../source/scene/0ac14a6474f663.html#f36)

Возвращает, имеет ли этот источник TileSet тайл-сцены с `id`.

<a id="entry-cdbb0579bfe5b9"></a>

### `remove_scene_tile(id: int) → void`

[tile_set.cpp, строка 5871](../source/scene/2f880a9dc947a7.html#f275)

Удалить тайл-сцену с `id`.

<a id="entry-61258da30eeb48"></a>

### `set_scene_tile_display_placeholder(id: int, display_placeholder: bool) → void`

[tile_set.cpp, строка 5857](../source/scene/2f880a9dc947a7.html#f273)

Устанавливает, должен ли тайл-сцена с `id` отображать заполнитель в редакторе. Это может быть полезно для сцен, которые не видны.

<a id="entry-3c3c608afda0e3"></a>

### `set_scene_tile_id(id: int, new_id: int) → void`

[tile_set.cpp, строка 5809](../source/scene/2f880a9dc947a7.html#f270)

Изменяет идентификатор тайла-сцены с `id` на `new_id`. Это завершится ошибкой, если уже есть тайл с идентификатором, равным `new_id`.

<a id="entry-639c17e1e47ef1"></a>

### `set_scene_tile_scene(id: int, packed_scene: PackedScene) → void`

[tile_set.cpp, строка 5827](../source/scene/2f880a9dc947a7.html#f271)

Назначает ресурс [PackedScene](type-PackedScene.md) тайлу-сцене с `id`. Это не сработает, если сцена не расширяет [CanvasItem](type-CanvasItem.md), поскольку для размещения сцены на [TileMapLayer](type-TileMapLayer.md) необходимы свойства позиционирования.

## Реализация в исходниках

- [scene/resources/2d/tile_set.cpp](../source/scene/2f880a9dc947a7.html)
- [scene/resources/2d/tile_set.h](../source/scene/0ac14a6474f663.html)
