# SpringBoneCollisionSphere3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SpringBoneCollision3D](type-SpringBoneCollision3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SpringBoneCollisionSphere3D.xml)

Столкновение в форме сферы, взаимодействующее с [SpringBoneSimulator3D](type-SpringBoneSimulator3D.md).

Столкновение в форме сферы, взаимодействующее с [SpringBoneSimulator3D](type-SpringBoneSimulator3D.md).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-b1655bcd65d449"></a>

### `inside`

Тип `bool` · Запись `set_inside` · Чтение `is_inside` · По умолчанию `false`

Если `true`, столкновение приводит к захвату сочленения внутри столкновения.

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `0.1`

Радиус сферы.

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[spring_bone_collision_sphere_3d.cpp, строка 35](../source/scene/3deced3fd776c8.html#f0)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[spring_bone_collision_sphere_3d.cpp, строка 42](../source/scene/3deced3fd776c8.html#f1)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-374b56f70f9b5d"></a>

### `set_inside(enabled: bool) → void`

[spring_bone_collision_sphere_3d.cpp, строка 46](../source/scene/3deced3fd776c8.html#f2)

Записывает значение свойства `inside`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-af60a4a0ea57ac"></a>

### `is_inside() → bool`

[spring_bone_collision_sphere_3d.cpp, строка 53](../source/scene/3deced3fd776c8.html#f3)

Возвращает значение свойства `inside`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/spring_bone_collision_sphere_3d.cpp](../source/scene/3deced3fd776c8.html)
