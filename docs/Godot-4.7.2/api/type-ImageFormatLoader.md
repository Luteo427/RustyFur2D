# ImageFormatLoader

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ImageFormatLoader.xml)

Базовый класс для добавления поддержки определенных форматов изображений.

Движок изначально поддерживает множество форматов изображений (PNG, SVG, JPEG, WebP и многие другие), но вы можете реализовать поддержку дополнительных форматов изображений, расширив [ImageFormatLoaderExtension](type-ImageFormatLoaderExtension.md).

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Константы и перечисления

<a id="entry-7de455b13a76fe"></a>

### `FLAG_NONE`

Значение `0` · Перечисление `LoaderFlags` · Битовая маска `true`

Поведение загрузки по умолчанию. Изображение не подвергается никакой обработке.

<a id="entry-1d6ed0bedf4ff5"></a>

### `FLAG_FORCE_LINEAR`

Значение `1` · Перечисление `LoaderFlags` · Битовая маска `true`

Если задано, изображение преобразуется из sRGB в линейное кодирование.

<a id="entry-fcac8181d70326"></a>

### `FLAG_CONVERT_COLORS`

Значение `2` · Перечисление `LoaderFlags` · Битовая маска `true`

Если задано, к изображению применяется предопределенная цветовая карта. Используется, когда `ResourceImporterTexture.editor/convert_colors_with_editor_theme` имеет значение `true`.

## Реализация в исходниках

- [core/io/image_loader.cpp](../source/core/ec7a7145bbfd8f.html)
- [core/io/image_loader.h](../source/core/c74e14a7d66a21.html)
