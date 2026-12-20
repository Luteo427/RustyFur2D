# ResourceImporterBitMap

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ResourceImporter](type-ResourceImporter.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ResourceImporterBitMap.xml)

Импортирует ресурс [BitMap](type-BitMap.md) (двумерный массив логических значений).

Ресурсы [BitMap](type-BitMap.md) обычно используются в качестве масок щелчков (нажфтий) в [TextureButton](type-TextureButton.md) и [TouchScreenButton](type-TouchScreenButton.md).

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Importing images](../manual/tutorials/assets_pipeline/importing_images.html)

## Свойства

<a id="entry-e2196c0a711214"></a>

### `create_from`

Тип `int` · По умолчанию `0`

Источник данных для использования при создании битовой карты.
**Черно-белый:** Пиксели, значение HSV которых больше `threshold`, будут считаться «включенными» (бит равен `true`). Если пиксель меньше или равен порогу, он будет считаться «отключенным» (бит равен `false`).
**Альфа:** Пиксели, значение альфа которых больше `threshold`, будут считаться «включенными» (бит равен `true`). Если пиксель меньше или равен порогу, он будет считаться «отключенным» (бит равен `false`).

<a id="entry-f692fb11917a2d"></a>

### `threshold`

Тип `float` · По умолчанию `0.5`

Порог, используемый для определения того, какие биты следует считать включенными или выключенными. См. также `create_from`.

## Реализация в исходниках

- [editor/import/resource_importer_bitmask.cpp](../source/editor/cc1a727e3c511e.html)
- [editor/import/resource_importer_bitmask.h](../source/editor/7294098a5b43bc.html)
