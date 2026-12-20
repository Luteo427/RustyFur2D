# AtlasTexture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AtlasTexture.xml)

Текстура, которая вырезает часть другой Texture2D.

Ресурс [Texture2D](type-Texture2D.md), который рисует только часть своей текстуры `atlas`, как определено `region`. Также можно задать дополнительное `margin`, что полезно для небольших корректировок.
Множественные ресурсы [AtlasTexture](type-AtlasTexture.md) можно обрезать из одного `atlas`. Упаковка множества меньших текстур в одну большую текстуру помогает оптимизировать затраты видеопамяти и вызовы рендеринга.
**Примечание:** [AtlasTexture](type-AtlasTexture.md) нельзя использовать в [AnimatedTexture](type-AnimatedTexture.md), и он не будет правильно размещаться в таких узлах, как [TextureRect](type-TextureRect.md) или [Sprite2D](type-Sprite2D.md). Чтобы разместить [AtlasTexture](type-AtlasTexture.md), измените его `region`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-024b1ffa1aaf3e"></a>

### `atlas`

Тип `Texture2D` · Запись `set_atlas` · Чтение `get_atlas`

Текстура, содержащая атлас. Может быть любого типа, наследуемого от [Texture2D](type-Texture2D.md), включая другой [AtlasTexture](type-AtlasTexture.md).

<a id="entry-add220f8defc34"></a>

### `filter_clip`

Тип `bool` · Запись `set_filter_clip` · Чтение `has_filter_clip` · По умолчанию `false`

Если `true`, область за пределами `region` обрезается, чтобы избежать утечки окружающих пикселей текстуры.

<a id="entry-030b79389402f9"></a>

### `margin`

Тип `Rect2` · Запись `set_margin` · Чтение `get_margin` · По умолчанию `Rect2(0, 0, 0, 0)`

Поле вокруг `region`. Полезно для небольших корректировок. Если задано `Rect2.size` этого свойства ("w" и "h" в редакторе), нарисованная текстура изменяет размер, чтобы вписаться в поле.

<a id="entry-1c3bd0bf21143f"></a>

### `region`

Тип `Rect2` · Запись `set_region` · Чтение `get_region` · По умолчанию `Rect2(0, 0, 0, 0)`

Область, используемая для построения `atlas`. Если хотя бы один из параметров размера области равен `0`, то для этой оси будет использоваться значение из `atlas`.
**Примечание:** Размер изображения всегда является целым числом, поэтому фактический размер области округляется в меньшую сторону.

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для AtlasTexture.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

## Дополнительные методы в дампе Windows

<a id="entry-db142a606fa727"></a>

### `set_atlas(atlas: Texture2D) → void`

[atlas_texture.cpp, строка 74](../source/scene/097f9e0af9adae.html#f4)

Записывает значение свойства `atlas`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6afb7446158844"></a>

### `get_atlas() → Texture2D`

[atlas_texture.cpp, строка 91](../source/scene/097f9e0af9adae.html#f5)

Возвращает значение свойства `atlas`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8c33c66a19451c"></a>

### `set_region(region: Rect2) → void`

[atlas_texture.cpp, строка 95](../source/scene/097f9e0af9adae.html#f6)

Записывает значение свойства `region`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b6a080ebb8ca8c"></a>

### `get_region() → Rect2`

[atlas_texture.cpp, строка 104](../source/scene/097f9e0af9adae.html#f7)

Возвращает значение свойства `region`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-601c755eeb5afb"></a>

### `set_margin(margin: Rect2) → void`

[atlas_texture.cpp, строка 108](../source/scene/097f9e0af9adae.html#f8)

Записывает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1b98ca89be053"></a>

### `get_margin() → Rect2`

[atlas_texture.cpp, строка 116](../source/scene/097f9e0af9adae.html#f9)

Возвращает значение свойства `margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-69c2546cc38f73"></a>

### `set_filter_clip(enable: bool) → void`

[atlas_texture.cpp, строка 120](../source/scene/097f9e0af9adae.html#f10)

Записывает значение свойства `filter_clip`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-13d056ee2b1f35"></a>

### `has_filter_clip() → bool`

[atlas_texture.cpp, строка 125](../source/scene/097f9e0af9adae.html#f11)

Возвращает значение свойства `filter_clip`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/atlas_texture.cpp](../source/scene/097f9e0af9adae.html)
