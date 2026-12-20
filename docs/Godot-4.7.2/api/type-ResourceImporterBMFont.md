# ResourceImporterBMFont

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ResourceImporter](type-ResourceImporter.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ResourceImporterBMFont.xml)

Импортирует растровый шрифт в формате BMFont (`.fnt`).

Формат BMFont — это формат, созданный программой [BMFont](https://www.angelcode.com/products/bmfont/). Существует также множество программ, совместимых с BMFont, например [BMGlyph](https://www.bmglyph.com/).
По сравнению с [ResourceImporterImageFont](type-ResourceImporterImageFont.md), [ResourceImporterBMFont](type-ResourceImporterBMFont.md) поддерживает растровые шрифты с различной шириной/высотой глифов.
См. также [ResourceImporterDynamicFont](type-ResourceImporterDynamicFont.md).

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Bitmap fonts - Using fonts](../manual/tutorials/ui/gui_using_fonts.html#bitmap-fonts)

## Свойства

<a id="entry-642820b3fafd9d"></a>

### `compress`

Тип `bool` · По умолчанию `true`

Если `true`, используется сжатие без потерь для результирующего шрифта.

<a id="entry-5ae4d512e1e57c"></a>

### `fallbacks`

Тип `Array` · По умолчанию `[]`

Список резервных шрифтов для использования, если глиф не найден в этом растровом шрифте. Шрифты в начале массива пробуются первыми.

<a id="entry-d081538056ad7d"></a>

### `scaling_mode`

Тип `int` · По умолчанию `2`

Режим масштабирования шрифта.

## Реализация в исходниках

- [editor/import/resource_importer_bmfont.cpp](../source/editor/a75f701dfad19f.html)
- [editor/import/resource_importer_bmfont.h](../source/editor/24a55232f54bb4.html)
