# Marker2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Marker2D.xml)

Общая подсказка по положению 2D для редактирования.

Общая подсказка положения 2D для редактирования. Это как обычный [Node2D](type-Node2D.md), но он отображается как крест в 2D-редакторе все время. Вы можете задать визуальный размер креста, используя гизмо в 2D-редакторе, когда выбран узел.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-481ebdbecc8a23"></a>

### `gizmo_extents`

Тип `float` · Запись `set_gizmo_extents` · Чтение `get_gizmo_extents` · По умолчанию `10.0`

Размер крестика гизмо, который отображается в редакторе.

## Дополнительные методы в дампе Windows

<a id="entry-cc5c925294029d"></a>

### `set_gizmo_extents(extents: float) → void`

[marker_2d.cpp, строка 95](../source/scene/db0031dc403d12.html#f4)

Записывает значение свойства `gizmo_extents`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4b116237bce4a1"></a>

### `get_gizmo_extents() → float`

[marker_2d.cpp, строка 100](../source/scene/db0031dc403d12.html#f5)

Возвращает значение свойства `gizmo_extents`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/marker_2d.cpp](../source/scene/db0031dc403d12.html)
