# StyleBoxLine

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [StyleBox](type-StyleBox.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StyleBoxLine.xml)

[StyleBox](type-StyleBox.md), отображающий одну линию заданного цвета и толщины.

[StyleBox](type-StyleBox.md), который отображает одну линию заданного цвета и толщины. Линия может быть как горизонтальной, так и вертикальной. Полезно для разделителей.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-da950eb218d3eb"></a>

### `color`

Тип `Color` · Запись `set_color` · Чтение `get_color` · По умолчанию `Color(0, 0, 0, 1)` · keywords `colour`

Цвет линии.

<a id="entry-a82a1c8cd66b4d"></a>

### `grow_begin`

Тип `float` · Запись `set_grow_begin` · Чтение `get_grow_begin` · По умолчанию `1.0`

Количество пикселей, на которое линия будет выходить за пределы [StyleBoxLine](type-StyleBoxLine.md). Если задано отрицательное значение, линия начнется внутри границ [StyleBoxLine](type-StyleBoxLine.md).

<a id="entry-c821481085b8ee"></a>

### `grow_end`

Тип `float` · Запись `set_grow_end` · Чтение `get_grow_end` · По умолчанию `1.0`

Количество пикселей, на которое линия выйдет за пределы границ [StyleBoxLine](type-StyleBoxLine.md). Если задано отрицательное значение, линия закончится внутри границ [StyleBoxLine](type-StyleBoxLine.md).

<a id="entry-eaf94cab97b7a5"></a>

### `thickness`

Тип `int` · Запись `set_thickness` · Чтение `get_thickness` · По умолчанию `1`

Толщина линии в пикселях.

<a id="entry-dbeb3198c66da5"></a>

### `vertical`

Тип `bool` · Запись `set_vertical` · Чтение `is_vertical` · По умолчанию `false`

Если `true`, линия будет вертикальной. Если `false`, линия будет горизонтальной.

## Дополнительные методы в дампе Windows

<a id="entry-5852d14330e554"></a>

### `set_color(color: Color) → void`

[style_box_line.cpp, строка 50](../source/scene/4f1d6319a091e1.html#f1)

Записывает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-465d04b33bcdb0"></a>

### `get_color() → Color`

[style_box_line.cpp, строка 55](../source/scene/4f1d6319a091e1.html#f2)

Возвращает значение свойства `color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-757df31eb7a532"></a>

### `set_thickness(thickness: int) → void`

[style_box_line.cpp, строка 59](../source/scene/4f1d6319a091e1.html#f3)

Записывает значение свойства `thickness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a46bb8a5f9ac91"></a>

### `get_thickness() → int`

[style_box_line.cpp, строка 64](../source/scene/4f1d6319a091e1.html#f4)

Возвращает значение свойства `thickness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-28d3c389e905ae"></a>

### `set_grow_begin(offset: float) → void`

[style_box_line.cpp, строка 86](../source/scene/4f1d6319a091e1.html#f9)

Записывает значение свойства `grow_begin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e55516962b3658"></a>

### `get_grow_begin() → float`

[style_box_line.cpp, строка 91](../source/scene/4f1d6319a091e1.html#f10)

Возвращает значение свойства `grow_begin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-61472ead64513d"></a>

### `set_grow_end(offset: float) → void`

[style_box_line.cpp, строка 77](../source/scene/4f1d6319a091e1.html#f7)

Записывает значение свойства `grow_end`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eaac48e00cf2d7"></a>

### `get_grow_end() → float`

[style_box_line.cpp, строка 82](../source/scene/4f1d6319a091e1.html#f8)

Возвращает значение свойства `grow_end`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a45bfe4c886b98"></a>

### `set_vertical(vertical: bool) → void`

[style_box_line.cpp, строка 68](../source/scene/4f1d6319a091e1.html#f5)

Записывает значение свойства `vertical`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-07940723d3bb00"></a>

### `is_vertical() → bool`

[style_box_line.cpp, строка 73](../source/scene/4f1d6319a091e1.html#f6)

Возвращает значение свойства `vertical`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/style_box_line.cpp](../source/scene/4f1d6319a091e1.html)
