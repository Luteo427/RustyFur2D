# SpringBoneCollisionCapsule3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SpringBoneCollision3D](type-SpringBoneCollision3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SpringBoneCollisionCapsule3D.xml)

Столкновение формы капсулы, взаимодействующее с [SpringBoneSimulator3D](type-SpringBoneSimulator3D.md).

Столкновение формы капсулы, взаимодействующее с [SpringBoneSimulator3D](type-SpringBoneSimulator3D.md).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `float` · Запись `set_height` · Чтение `get_height` · По умолчанию `0.5`

Полная высота капсулы, включая полусферы.
**Примечание:** `height` капсулы должна быть как минимум вдвое больше `radius`. В противном случае капсула станет сферической. Если `height` меньше удвоенного `radius`, свойства корректируются до допустимого значения.

<a id="entry-b1655bcd65d449"></a>

### `inside`

Тип `bool` · Запись `set_inside` · Чтение `is_inside` · По умолчанию `false`

Если `true`, столкновение приводит к захвату сочленения внутри столкновения.

<a id="entry-1006f770c94af0"></a>

### `mid_height`

Тип `float` · Запись `set_mid_height` · Чтение `get_mid_height`

Высота капсулы, исключая полусферы. Это высота центральной цилиндрической части в середине капсулы, и это расстояние между центрами двух полусфер. Это оболочка для `height`.

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `0.1`

Радиус капсулы.
**Примечание:** `radius` капсулы не может быть больше половины её `height`. В противном случае капсула становится сферической. Если `radius` больше половины `height`, свойства корректируются до допустимого значения.

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[spring_bone_collision_capsule_3d.cpp, строка 36](../source/scene/4834a78f9efb1c.html#f0)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[spring_bone_collision_capsule_3d.cpp, строка 46](../source/scene/4834a78f9efb1c.html#f1)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f11185f84189e6"></a>

### `set_height(height: float) → void`

[spring_bone_collision_capsule_3d.cpp, строка 50](../source/scene/4834a78f9efb1c.html#f2)

Записывает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e795c379b39894"></a>

### `get_height() → float`

[spring_bone_collision_capsule_3d.cpp, строка 60](../source/scene/4834a78f9efb1c.html#f3)

Возвращает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-25554b258243ff"></a>

### `set_mid_height(mid_height: float) → void`

[spring_bone_collision_capsule_3d.cpp, строка 64](../source/scene/4834a78f9efb1c.html#f4)

Записывает значение свойства `mid_height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-69093e1029cf2c"></a>

### `get_mid_height() → float`

[spring_bone_collision_capsule_3d.cpp, строка 72](../source/scene/4834a78f9efb1c.html#f5)

Возвращает значение свойства `mid_height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-374b56f70f9b5d"></a>

### `set_inside(enabled: bool) → void`

[spring_bone_collision_capsule_3d.cpp, строка 76](../source/scene/4834a78f9efb1c.html#f6)

Записывает значение свойства `inside`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-af60a4a0ea57ac"></a>

### `is_inside() → bool`

[spring_bone_collision_capsule_3d.cpp, строка 83](../source/scene/4834a78f9efb1c.html#f7)

Возвращает значение свойства `inside`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/spring_bone_collision_capsule_3d.cpp](../source/scene/4834a78f9efb1c.html)
