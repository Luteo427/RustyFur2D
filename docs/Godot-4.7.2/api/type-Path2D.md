# Path2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Path2D.xml)

Содержит путь [Curve2D](type-Curve2D.md) для следования узлов [PathFollow2D](type-PathFollow2D.md).

Может иметь [PathFollow2D](type-PathFollow2D.md) дочерних узлов, перемещающихся вдоль [Curve2D](type-Curve2D.md). См. [PathFollow2D](type-PathFollow2D.md) для получения дополнительной информации об использовании.
**Примечание:** Путь рассматривается как относительный к перемещенным узлам (дочерним элементам [PathFollow2D](type-PathFollow2D.md)). Таким образом, кривая обычно должна начинаться с нулевого вектора (`(0, 0)`).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-7566e9fcbcbcf8"></a>

### `curve`

Тип `Curve2D` · Запись `set_curve` · Чтение `get_curve`

[Curve2D](type-Curve2D.md), описывающая путь.

## Дополнительные методы в дампе Windows

<a id="entry-0be2d5261ebda2"></a>

### `set_curve(curve: Curve2D) → void`

[path_2d.cpp, строка 272](../source/scene/3767f038ce70d7.html#f8)

Записывает значение свойства `curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c63b4ae015a54b"></a>

### `get_curve() → Curve2D`

[path_2d.cpp, строка 286](../source/scene/3767f038ce70d7.html#f9)

Возвращает значение свойства `curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/path_2d.cpp](../source/scene/3767f038ce70d7.html)
