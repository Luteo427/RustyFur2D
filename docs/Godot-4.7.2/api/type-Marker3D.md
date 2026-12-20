# Marker3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Marker3D.xml)

Общая подсказка по положению в 3D для редактирования.

Общая подсказка положения 3D для редактирования. Это как обычный [Node3D](type-Node3D.md), но он всегда отображается в виде крестика в 3D-редакторе.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-481ebdbecc8a23"></a>

### `gizmo_extents`

Тип `float` · Запись `set_gizmo_extents` · Чтение `get_gizmo_extents` · По умолчанию `0.25`

Размер крестика гизмо, который отображается в редакторе.

## Дополнительные методы в дампе Windows

<a id="entry-cc5c925294029d"></a>

### `set_gizmo_extents(extents: float) → void`

[marker_3d.cpp, строка 35](../source/scene/0c12e14474b31c.html#f0)

Записывает значение свойства `gizmo_extents`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4b116237bce4a1"></a>

### `get_gizmo_extents() → float`

[marker_3d.cpp, строка 43](../source/scene/0c12e14474b31c.html#f1)

Возвращает значение свойства `gizmo_extents`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/marker_3d.cpp](../source/scene/0c12e14474b31c.html)
