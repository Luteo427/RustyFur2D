# BoneAttachment3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/BoneAttachment3D.xml)

Узел, который динамически копирует или переопределяет 3D-преобразование кости в ее родителе [Skeleton3D](type-Skeleton3D.md).

Этот узел выбирает кость в [Skeleton3D](type-Skeleton3D.md) и присоединяется к ней. Это означает, что узел [BoneAttachment3D](type-BoneAttachment3D.md) будет либо динамически копировать, либо переопределять 3D-преобразование выбранной кости.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-0a480107172a60"></a>

### `get_skeleton() → Skeleton3D`

[bone_attachment_3d.cpp, строка 133](../source/scene/78b56afbe5b603.html#f4)

Возвращает родительский или внешний узел [Skeleton3D](type-Skeleton3D.md), если он существует, в противном случае возвращает `null`.

<a id="entry-c41099290dee47"></a>

### `on_skeleton_update() → void`

[bone_attachment_3d.cpp, строка 302](../source/scene/78b56afbe5b603.html#f18)

Функция, которая вызывается автоматически при обновлении [Skeleton3D](type-Skeleton3D.md). Эта функция — то, где узел [BoneAttachment3D](type-BoneAttachment3D.md) обновляет свое положение, чтобы оно было правильно привязано, когда он *не* настроен на переопределение позы кости.

## Свойства

<a id="entry-7270d6679f29d8"></a>

### `bone_idx`

Тип `int` · Запись `set_bone_idx` · Чтение `get_bone_idx` · По умолчанию `-1`

Индекс прикрепленной кости.

<a id="entry-b103cf530d9301"></a>

### `bone_name`

Тип `String` · Запись `set_bone_name` · Чтение `get_bone_name` · По умолчанию `""`

Название прикрепленной кости.

<a id="entry-d92d73158eecad"></a>

### `external_skeleton`

Тип `NodePath` · Запись `set_external_skeleton` · Чтение `get_external_skeleton`

[NodePath](type-NodePath.md) к внешнему узлу [Skeleton3D](type-Skeleton3D.md).

<a id="entry-0fa2af8d28d169"></a>

### `override_pose`

Тип `bool` · Запись `set_override_pose` · Чтение `get_override_pose` · По умолчанию `false`

Будет ли узел [BoneAttachment3D](type-BoneAttachment3D.md) переопределять позу кости, к которой он прикреплен. Если установлено значение `true`, узел [BoneAttachment3D](type-BoneAttachment3D.md) может изменять позу кости. Если установлено значение `false`, [BoneAttachment3D](type-BoneAttachment3D.md) всегда будет устанавливаться на преобразование кости.
**Примечание:** Это переопределение выполняется прерывающимся образом в процессе обновления скелета с использованием сигналов из-за старого дизайна. Это может вызвать непреднамеренное поведение при одновременном использовании с [SkeletonModifier3D](type-SkeletonModifier3D.md).

<a id="entry-f3b676bf673813"></a>

### `physics_interpolation_mode`

Тип `int` · Запись `set_physics_interpolation_mode` · Чтение `get_physics_interpolation_mode` · Переопределяет `Node` · Перечисление `Node.PhysicsInterpolationMode` · По умолчанию `2`

Свойство унаследовано от [Node](type-Node.md). Здесь приведено значение для BoneAttachment3D.

Режим интерполяции физики для данного узла. Действует только в том случае, если `ProjectSettings.physics/common/physics_interpolation` или `SceneTree.physics_interpolation` имеет значение `true`.
По умолчанию узлы наследуют режим интерполяции физики от своего родителя. Это свойство может включать или отключать интерполяцию физики индивидуально для каждого узла, независимо от режима интерполяции физики их родителей.
**Примечание:** В некоторых типах узлов, таких как [VehicleWheel3D](type-VehicleWheel3D.md), интерполяция физики отключена по умолчанию, поскольку они используют собственное решение.
**Примечание:** При телепортации узла в удалённое положение рекомендуется временно отключить интерполяцию с помощью `Node.reset_physics_interpolation` *после* перемещения узла. Это позволит избежать визуального перехода между старым и новым положением.

<a id="entry-45266091d04620"></a>

### `use_external_skeleton`

Тип `bool` · Запись `set_use_external_skeleton` · Чтение `get_use_external_skeleton` · По умолчанию `false`

Будет ли узел [BoneAttachment3D](type-BoneAttachment3D.md) использовать внешний узел [Skeleton3D](type-Skeleton3D.md) вместо того, чтобы пытаться использовать свой родительский узел как [Skeleton3D](type-Skeleton3D.md). Если установлено значение `true`, узел [BoneAttachment3D](type-BoneAttachment3D.md) будет использовать внешний узел [Skeleton3D](type-Skeleton3D.md), установленный в `external_skeleton`.

## Дополнительные методы в дампе Windows

<a id="entry-4c37a6f38483e6"></a>

### `set_bone_name(bone_name: String) → void`

[bone_attachment_3d.cpp, строка 186](../source/scene/78b56afbe5b603.html#f7)

Записывает значение свойства `bone_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0be24c1729c139"></a>

### `get_bone_name() → String`

[bone_attachment_3d.cpp, строка 194](../source/scene/78b56afbe5b603.html#f8)

Возвращает значение свойства `bone_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b6f8b982720004"></a>

### `set_bone_idx(bone_idx: int) → void`

[bone_attachment_3d.cpp, строка 198](../source/scene/78b56afbe5b603.html#f9)

Записывает значение свойства `bone_idx`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0b0ea183861ac1"></a>

### `get_bone_idx() → int`

[bone_attachment_3d.cpp, строка 224](../source/scene/78b56afbe5b603.html#f10)

Возвращает значение свойства `bone_idx`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4d2b6e0c0a45b3"></a>

### `set_override_pose(override_pose: bool) → void`

[bone_attachment_3d.cpp, строка 228](../source/scene/78b56afbe5b603.html#f11)

Записывает значение свойства `override_pose`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0d68498a6a4606"></a>

### `get_override_pose() → bool`

[bone_attachment_3d.cpp, строка 246](../source/scene/78b56afbe5b603.html#f12)

Возвращает значение свойства `override_pose`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-980132b16edeaa"></a>

### `set_use_external_skeleton(use_external_skeleton: bool) → void`

[bone_attachment_3d.cpp, строка 250](../source/scene/78b56afbe5b603.html#f13)

Записывает значение свойства `use_external_skeleton`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dd92dc7b838b5b"></a>

### `get_use_external_skeleton() → bool`

[bone_attachment_3d.cpp, строка 263](../source/scene/78b56afbe5b603.html#f14)

Возвращает значение свойства `use_external_skeleton`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0244edfea48232"></a>

### `set_external_skeleton(external_skeleton: NodePath) → void`

[bone_attachment_3d.cpp, строка 267](../source/scene/78b56afbe5b603.html#f15)

Записывает значение свойства `external_skeleton`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f066ca144379b4"></a>

### `get_external_skeleton() → NodePath`

[bone_attachment_3d.cpp, строка 273](../source/scene/78b56afbe5b603.html#f16)

Возвращает значение свойства `external_skeleton`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/bone_attachment_3d.compat.inc](../source/scene/04bef228dafec7.html)
- [scene/3d/bone_attachment_3d.cpp](../source/scene/78b56afbe5b603.html)
