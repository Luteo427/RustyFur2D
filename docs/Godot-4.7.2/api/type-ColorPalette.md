# ColorPalette

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ColorPalette.xml)

Класс ресурсов для управления палитрой цветов, которую можно загрузить и сохранить с помощью [ColorPicker](type-ColorPicker.md).

Ресурс [ColorPalette](type-ColorPalette.md) предназначен для хранения и управления коллекцией цветов. Этот ресурс полезен в сценариях, где требуется предопределенный набор цветов, например, для создания тем, проектирования пользовательских интерфейсов или управления игровыми ресурсами. Встроенный элемент управления [ColorPicker](type-ColorPicker.md) также может использовать [ColorPalette](type-ColorPalette.md) без дополнительного кода.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-fb4d58b5211f1e"></a>

### `colors`

Тип `PackedColorArray` · Запись `set_colors` · Чтение `get_colors` · По умолчанию `PackedColorArray()`

[PackedColorArray](type-PackedColorArray.md), содержащий цвета в палитре.

## Дополнительные методы в дампе Windows

<a id="entry-9c0aabae229202"></a>

### `set_colors(colors: PackedColorArray) → void`

[color_palette.cpp, строка 35](../source/scene/17d3cc6e68709a.html#f0)

Записывает значение свойства `colors`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-75d22b69b77727"></a>

### `get_colors() → PackedColorArray`

[color_palette.cpp, строка 39](../source/scene/17d3cc6e68709a.html#f1)

Возвращает значение свойства `colors`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/color_palette.cpp](../source/scene/17d3cc6e68709a.html)
