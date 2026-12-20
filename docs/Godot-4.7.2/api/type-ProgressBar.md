# ProgressBar

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Range](type-Range.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ProgressBar.xml)

Элемент управления, используемый для визуального представления процента.

Элемент управления, используемый для визуального представления процента. Показывает процент заполнения в центре. Может также использоваться для отображения неопределенного прогресса. Для большего количества режимов заполнения используйте [TextureProgressBar](type-TextureProgressBar.md).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-c2dc06c562547b"></a>

### `editor_preview_indeterminate`

Тип `bool` · Запись `set_editor_preview_indeterminate` · Чтение `is_editor_preview_indeterminate_enabled`

Если `false`, анимация `indeterminate` будет приостановлена в редакторе.

<a id="entry-df45335b4892a2"></a>

### `fill_mode`

Тип `int` · Запись `set_fill_mode` · Чтение `get_fill_mode` · По умолчанию `0`

Направление заполнения. См. `FillMode` для возможных значений.

<a id="entry-ec63b49969c297"></a>

### `indeterminate`

Тип `bool` · Запись `set_indeterminate` · Чтение `is_indeterminate` · По умолчанию `false`

Если установлено значение `true`, индикатор выполнения показывает, что с анимацией что-то происходит, но не показывает процент или значение заполнения.

<a id="entry-c6b72c4bd56b31"></a>

### `show_percentage`

Тип `bool` · Запись `set_show_percentage` · Чтение `is_percentage_shown` · По умолчанию `true`

Если `true`, процент заполнения отображается на панели.

## Элементы темы

<a id="entry-2b4a4a5cd8ae23"></a>

### `font_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

Цвет текста.

<a id="entry-7626b430a7da97"></a>

### `font_outline_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

Оттенок контура текста [ProgressBar](type-ProgressBar.md).

<a id="entry-3ef5ee29fafa47"></a>

### `outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер контура текста.
**Примечание:** При использовании шрифта с включенным `FontFile.multichannel_signed_distance_field` его `FontFile.msdf_pixel_range` должен быть установлен как минимум в *дважды* значения `outline_size`, чтобы контур выглядел правильно. В противном случае контур может оказаться обрезанным раньше, чем предполагалось.

<a id="entry-2acbc27559c66f"></a>

### `font`

Категория темы `font` · Тип `Font`

Шрифт, используемый для отображения процента заполнения, если `show_percentage` имеет значение `true`.

<a id="entry-7e868d7856e136"></a>

### `font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта, используемый для отображения процента заполнения, если `show_percentage` имеет значение `true`.

<a id="entry-d22e32cb564c58"></a>

### `background`

Категория темы `style` · Тип `StyleBox`

Стиль фона.

<a id="entry-a421a1e468d776"></a>

### `fill`

Категория темы `style` · Тип `StyleBox`

Стиль прогресса (То есть та часть, которая заполняет полосу).

## Константы и перечисления

<a id="entry-c3f87c1153f05f"></a>

### `FILL_BEGIN_TO_END`

Значение `0` · Перечисление `FillMode`

Полоса прогресса заполняется от начала до конца горизонтально, в соответствии с направлением языка. Если `Control.is_layout_rtl` возвращает `false`, она заполняется слева направо, а если возвращает `true`, она заполняется справа налево.

<a id="entry-1041f0c2d847c2"></a>

### `FILL_END_TO_BEGIN`

Значение `1` · Перечисление `FillMode`

Полоса прогресса заполняется от конца к началу горизонтально, в соответствии с направлением языка. Если `Control.is_layout_rtl` возвращает `false`, она заполняется справа налево, а если возвращает `true`, она заполняется слева направо.

<a id="entry-ef8bf30add255b"></a>

### `FILL_TOP_TO_BOTTOM`

Значение `2` · Перечисление `FillMode`

Прогресс заполняется сверху вниз.

<a id="entry-ae56dcd0ec1ab2"></a>

### `FILL_BOTTOM_TO_TOP`

Значение `3` · Перечисление `FillMode`

Прогресс заполняется снизу вверх.

## Дополнительные методы в дампе Windows

<a id="entry-bd2896ff4185bc"></a>

### `set_fill_mode(mode: int) → void`

[progress_bar.cpp, строка 201](../source/scene/7756b7cae35250.html#f3)

Записывает значение свойства `fill_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-97ff0b4847b452"></a>

### `get_fill_mode() → int`

[progress_bar.cpp, строка 208](../source/scene/7756b7cae35250.html#f4)

Возвращает значение свойства `fill_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-31927db4f09cfe"></a>

### `set_show_percentage(visible: bool) → void`

[progress_bar.cpp, строка 212](../source/scene/7756b7cae35250.html#f5)

Записывает значение свойства `show_percentage`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-54f1174861aecd"></a>

### `is_percentage_shown() → bool`

[progress_bar.cpp, строка 221](../source/scene/7756b7cae35250.html#f6)

Возвращает значение свойства `show_percentage`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-161aafdfb3e074"></a>

### `set_indeterminate(indeterminate: bool) → void`

[progress_bar.cpp, строка 225](../source/scene/7756b7cae35250.html#f7)

Записывает значение свойства `indeterminate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-887f9733d36766"></a>

### `is_indeterminate() → bool`

[progress_bar.cpp, строка 240](../source/scene/7756b7cae35250.html#f8)

Возвращает значение свойства `indeterminate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5115b9f23c81e5"></a>

### `set_editor_preview_indeterminate(preview_indeterminate: bool) → void`

[progress_bar.cpp, строка 244](../source/scene/7756b7cae35250.html#f9)

Записывает значение свойства `editor_preview_indeterminate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-54e5fcbe542221"></a>

### `is_editor_preview_indeterminate_enabled() → bool`

[progress_bar.cpp, строка 257](../source/scene/7756b7cae35250.html#f10)

Возвращает значение свойства `editor_preview_indeterminate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/progress_bar.cpp](../source/scene/7756b7cae35250.html)
