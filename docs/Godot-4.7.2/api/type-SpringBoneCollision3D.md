# SpringBoneCollision3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SpringBoneCollision3D.xml)

Базовый класс столкновения, взаимодействующий с [SpringBoneSimulator3D](type-SpringBoneSimulator3D.md).

Столкновение может быть дочерним элементом [SpringBoneSimulator3D](type-SpringBoneSimulator3D.md). Если оно не является дочерним элементом [SpringBoneSimulator3D](type-SpringBoneSimulator3D.md), оно не оказывает никакого эффекта.
Столкновение и скольжение выполняются в процессе модификации [SpringBoneSimulator3D](type-SpringBoneSimulator3D.md) в порядке его списка столкновений, который задается `SpringBoneSimulator3D.set_collision_path`. Если `SpringBoneSimulator3D.are_all_child_collisions_enabled` равен `true`, порядок соответствует [SceneTree](type-SceneTree.md).
Если задан `bone`, он синхронизируется с позой кости предка [Skeleton3D](type-Skeleton3D.md), что выполняется до процесса модификации [SpringBoneSimulator3D](type-SpringBoneSimulator3D.md) в качестве предварительного процесса.
**Предупреждение:** Масштабированный [SpringBoneCollision3D](type-SpringBoneCollision3D.md), скорее всего, не будет вести себя так, как ожидается. Убедитесь, что родительский [Skeleton3D](type-Skeleton3D.md) и его кости не масштабированы.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-0a480107172a60"></a>

### `get_skeleton() → Skeleton3D`

[spring_bone_collision_3d.cpp, строка 72](../source/scene/b8ac385cbb5d84.html#f3)

Модификаторы `const`

Получить родительский узел [Skeleton3D](type-Skeleton3D.md) родительского узла [SpringBoneSimulator3D](type-SpringBoneSimulator3D.md), если он найден.

## Свойства

<a id="entry-37bb8571579fe5"></a>

### `bone`

Тип `int` · Запись `set_bone` · Чтение `get_bone` · По умолчанию `-1`

Индекс прикрепленной кости.

<a id="entry-b103cf530d9301"></a>

### `bone_name`

Тип `String` · Запись `set_bone_name` · Чтение `get_bone_name` · По умолчанию `""`

Название прикрепленной кости.

<a id="entry-a455eac4b70f2b"></a>

### `position_offset`

Тип `Vector3` · Запись `set_position_offset` · Чтение `get_position_offset`

Смещение положения относительно положения позы `bone` [Skeleton3D](type-Skeleton3D.md).

<a id="entry-6135132d5ee765"></a>

### `rotation_offset`

Тип `Quaternion` · Запись `set_rotation_offset` · Чтение `get_rotation_offset`

Смещение вращения относительно вращения позы `bone` [Skeleton3D](type-Skeleton3D.md).

## Дополнительные методы в дампе Windows

<a id="entry-4c37a6f38483e6"></a>

### `set_bone_name(bone_name: String) → void`

[spring_bone_collision_3d.cpp, строка 80](../source/scene/b8ac385cbb5d84.html#f4)

Записывает значение свойства `bone_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0be24c1729c139"></a>

### `get_bone_name() → String`

[spring_bone_collision_3d.cpp, строка 88](../source/scene/b8ac385cbb5d84.html#f5)

Возвращает значение свойства `bone_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aced536146ca3d"></a>

### `set_bone(bone: int) → void`

[spring_bone_collision_3d.cpp, строка 92](../source/scene/b8ac385cbb5d84.html#f6)

Записывает значение свойства `bone`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a48274cf0d2bdb"></a>

### `get_bone() → int`

[spring_bone_collision_3d.cpp, строка 108](../source/scene/b8ac385cbb5d84.html#f7)

Возвращает значение свойства `bone`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-156b6812eebd53"></a>

### `set_position_offset(offset: Vector3) → void`

[spring_bone_collision_3d.cpp, строка 112](../source/scene/b8ac385cbb5d84.html#f8)

Записывает значение свойства `position_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c2ba30def9dad6"></a>

### `get_position_offset() → Vector3`

[spring_bone_collision_3d.cpp, строка 123](../source/scene/b8ac385cbb5d84.html#f9)

Возвращает значение свойства `position_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3723c3bc7bafd3"></a>

### `set_rotation_offset(offset: Quaternion) → void`

[spring_bone_collision_3d.cpp, строка 127](../source/scene/b8ac385cbb5d84.html#f10)

Записывает значение свойства `rotation_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e7c82071bf40a5"></a>

### `get_rotation_offset() → Quaternion`

[spring_bone_collision_3d.cpp, строка 138](../source/scene/b8ac385cbb5d84.html#f11)

Возвращает значение свойства `rotation_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/spring_bone_collision_3d.cpp](../source/scene/b8ac385cbb5d84.html)
