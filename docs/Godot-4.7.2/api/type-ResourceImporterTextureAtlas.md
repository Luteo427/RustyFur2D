# ResourceImporterTextureAtlas

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ResourceImporter](type-ResourceImporter.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ResourceImporterTextureAtlas.xml)

Импортирует коллекцию текстур из изображения PNG в оптимизированный [AtlasTexture](type-AtlasTexture.md) для 2D-рендеринга.

Это импортирует коллекцию текстур из изображения PNG в [AtlasTexture](type-AtlasTexture.md) или 2D [ArrayMesh](type-ArrayMesh.md). Это можно использовать для экономии памяти при импорте 2D-анимаций из spritesheets. Текстурные атласы поддерживаются только в 2D-рендеринге, а не в 3D. См. также [ResourceImporterTexture](type-ResourceImporterTexture.md) и [ResourceImporterLayeredTexture](type-ResourceImporterLayeredTexture.md).
**Примечание:** [ResourceImporterTextureAtlas](type-ResourceImporterTextureAtlas.md) не обрабатывает импорт [TileSetAtlasSource](type-TileSetAtlasSource.md), который создается с помощью редактора [TileSet](type-TileSet.md).

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-e9f6d03065997b"></a>

### `atlas_file`

Тип `String` · По умолчанию `""`

Путь к листу спрайтов атласа. Этот путь *должен* быть установлен на действительный путь к PNG-изображению. В противном случае атлас не будет импортирован.

<a id="entry-fffd017e4e4619"></a>

### `crop_to_region`

Тип `bool` · По умолчанию `false`

Если `true`, то пустые области удаляются из атласа. Это влияет только на окончательное позиционирование спрайта, а не на хранение. См. также `trim_alpha_border_from_region`.
**Примечание:** Действует только если `import_mode` — **Region**.

<a id="entry-0abc3b5daaf47d"></a>

### `import_mode`

Тип `int` · По умолчанию `0`

**Region:** Импортирует атлас в ресурс [AtlasTexture](type-AtlasTexture.md), который визуализируется как прямоугольник. Это быстро визуализируется, но прозрачные области все равно должны визуализироваться, если их невозможно эффективно обрезать с помощью `trim_alpha_border_from_region`. Это может снизить производительность при визуализации больших спрайтов на экране.
**Mesh:** Импортирует атлас как ресурс [ArrayMesh](type-ArrayMesh.md), сохраняя исходное растровое изображение видимым (но визуализируя его как многоугольник). Это можно использовать для снижения скорости заполнения при визуализации больших прозрачных спрайтов за счет более медленной визуализации, если в спрайте мало или совсем нет прозрачных областей.

<a id="entry-78f2af0657a8e3"></a>

### `trim_alpha_border_from_region`

Тип `bool` · По умолчанию `true`

Если `true`, обрезает область, чтобы исключить полностью прозрачные пиксели, используя прямоугольник обрезки (который никогда не поворачивается). Это можно использовать для экономии памяти. См. также `crop_to_region`.
**Примечание:** Действует только если `import_mode` равно **Region**.

## Реализация в исходниках

- [editor/import/resource_importer_texture_atlas.cpp](../source/editor/85107b1417d5d6.html)
- [editor/import/resource_importer_texture_atlas.h](../source/editor/ea849d5a415067.html)
