# Path3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Path3D.xml)

Содержит путь [Curve3D](type-Curve3D.md) для следования узлов [PathFollow3D](type-PathFollow3D.md).

Может иметь [PathFollow3D](type-PathFollow3D.md) дочерних узлов, перемещающихся вдоль [Curve3D](type-Curve3D.md). См. [PathFollow3D](type-PathFollow3D.md) для получения дополнительной информации об использовании.
Обратите внимание, что путь рассматривается как относительный к перемещенным узлам (дочерним элементам [PathFollow3D](type-PathFollow3D.md)). Таким образом, кривая обычно должна начинаться с нулевого вектора `(0, 0, 0)`.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-7566e9fcbcbcf8"></a>

### `curve`

Тип `Curve3D` · Запись `set_curve` · Чтение `get_curve`

[Curve3D](type-Curve3D.md), описывающая путь.

<a id="entry-ca8117304fd6c9"></a>

### `debug_custom_color`

Тип `Color` · Запись `set_debug_custom_color` · Чтение `get_debug_custom_color` · По умолчанию `Color(0, 0, 0, 1)`

Пользовательский цвет, используемый для отрисовки контура в редакторе. Если установлено значение `Color.BLACK` (как по умолчанию), используется цвет, заданный в `ProjectSettings.debug/shapes/paths/geometry_color`.

## Сигналы

<a id="entry-0384ca8319361f"></a>

### `curve_changed()`

Выпускается при изменении `curve`.

<a id="entry-670cb0bd296295"></a>

### `debug_color_changed()`

Испускается при изменении `debug_custom_color`.

## Дополнительные методы в дампе Windows

<a id="entry-3a5897fdd642e2"></a>

### `set_curve(curve: Curve3D) → void`

[path_3d.cpp, строка 241](../source/scene/5230e13f4663e5.html#f10)

Записывает значение свойства `curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-82ea463088b6c1"></a>

### `get_curve() → Curve3D`

[path_3d.cpp, строка 254](../source/scene/5230e13f4663e5.html#f11)

Возвращает значение свойства `curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a384cc6c5506b7"></a>

### `set_debug_custom_color(debug_custom_color: Color) → void`

[path_3d.cpp, строка 180](../source/scene/5230e13f4663e5.html#f5)

Записывает значение свойства `debug_custom_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-00f54562a1d6dd"></a>

### `get_debug_custom_color() → Color`

[path_3d.cpp, строка 189](../source/scene/5230e13f4663e5.html#f7)

Возвращает значение свойства `debug_custom_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/path_3d.cpp](../source/scene/5230e13f4663e5.html)
