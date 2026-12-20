# CopyTransformModifier3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [BoneConstraint3D](type-BoneConstraint3D.md) → [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CopyTransformModifier3D.xml)

[SkeletonModifier3D](type-SkeletonModifier3D.md), который применяет преобразование к кости, скопированной из ссылки.

Примените скопированное преобразование набора костей, полученное методом `BoneConstraint3D.set_reference_bone`, к набору костей, полученному методом `BoneConstraint3D.set_apply_bone`, обработав его с помощью масок и параметров.
Существует 4 способа применения преобразования, в зависимости от комбинации `set_relative` и `set_additive`.
**Относительное + Аддитивное:**
- Извлеките опорную позу относительно остальных и добавьте её к позе применяемой кости.
**Относительное + Неаддитивное:**
- Извлеките опорную позу относительно остальных и добавьте её к позе применяемой кости.
**Неотносительное + Аддитивное:**
- Извлеките опорную позу абсолютно и добавьте её к позе применяемой кости.
**Не относительная + Не аддитивная:**
- Извлекаем эталонную позу абсолютно, и поза применяемой кости заменяется ею.
**Примечание:** Опция «Относительная» доступна только в том случае, если `BoneConstraint3D.get_reference_type` равен `BoneConstraint3D.REFERENCE_TYPE_BONE`. См. также [enumBoneConstraint3D.ReferenceType].

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-49e4f4026bd21c"></a>

### `get_axis_flags(index: int) → int`

[copy_transform_modifier_3d.cpp, строка 139](../source/scene/63af40ef0b93e0.html#f8)

Модификаторы `const`

Перечисление результата `CopyTransformModifier3D.AxisFlag`

Возвращает флаги оси настройки `index`.

<a id="entry-ace04227a4d91b"></a>

### `get_copy_flags(index: int) → int`

[copy_transform_modifier_3d.cpp, строка 126](../source/scene/63af40ef0b93e0.html#f6)

Модификаторы `const`

Перечисление результата `CopyTransformModifier3D.TransformFlag`

Возвращает флаги копирования настройки `index`.

<a id="entry-931acc975bc3e0"></a>

### `get_invert_flags(index: int) → int`

[copy_transform_modifier_3d.cpp, строка 152](../source/scene/63af40ef0b93e0.html#f10)

Модификаторы `const`

Перечисление результата `CopyTransformModifier3D.AxisFlag`

Возвращает инвертированные флаги настройки в `index`.

<a id="entry-6b83ecca036176"></a>

### `is_additive(index: int) → bool`

[copy_transform_modifier_3d.cpp, строка 320](../source/scene/63af40ef0b93e0.html#f32)

Модификаторы `const`

Возвращает `true`, если в настройке `index` включена опция добавления.

<a id="entry-705166c990a4f7"></a>

### `is_axis_x_enabled(index: int) → bool`

[copy_transform_modifier_3d.cpp, строка 216](../source/scene/63af40ef0b93e0.html#f18)

Модификаторы `const`

Возвращает `true`, если флаги включения имеют флаг для оси X в настройке в `index`. См. также `set_axis_flags`.

<a id="entry-ec71e0ec376f3e"></a>

### `is_axis_x_inverted(index: int) → bool`

[copy_transform_modifier_3d.cpp, строка 264](../source/scene/63af40ef0b93e0.html#f24)

Модификаторы `const`

Возвращает `true`, если флаги инвертирования имеют флаг для оси X в настройке в `index`. См. также `set_invert_flags`.

<a id="entry-489957d23a7829"></a>

### `is_axis_y_enabled(index: int) → bool`

[copy_transform_modifier_3d.cpp, строка 232](../source/scene/63af40ef0b93e0.html#f20)

Модификаторы `const`

Возвращает `true`, если флаги включения имеют флаг для оси Y в настройке в `index`. См. также `set_axis_flags`.

<a id="entry-dd1042d7a7eb97"></a>

### `is_axis_y_inverted(index: int) → bool`

[copy_transform_modifier_3d.cpp, строка 280](../source/scene/63af40ef0b93e0.html#f26)

Модификаторы `const`

Возвращает `true`, если флаги инвертирования имеют флаг для оси Y в настройке в `index`. См. также `set_invert_flags`.

<a id="entry-e391f46cf41791"></a>

### `is_axis_z_enabled(index: int) → bool`

[copy_transform_modifier_3d.cpp, строка 248](../source/scene/63af40ef0b93e0.html#f22)

Модификаторы `const`

Возвращает `true`, если флаги включения имеют флаг для оси Z в настройке в `index`. См. также `set_axis_flags`.

<a id="entry-b22e003b9ea037"></a>

### `is_axis_z_inverted(index: int) → bool`

[copy_transform_modifier_3d.cpp, строка 296](../source/scene/63af40ef0b93e0.html#f28)

Модификаторы `const`

Возвращает `true`, если флаги инвертирования имеют флаг для оси Z в настройке в `index`. См. также `set_invert_flags`.

<a id="entry-24215cb4904746"></a>

### `is_position_copying(index: int) → bool`

[copy_transform_modifier_3d.cpp, строка 168](../source/scene/63af40ef0b93e0.html#f12)

Модификаторы `const`

Возвращает `true`, если флаги копирования имеют флаг для позиции в настройке в `index`. См. также `set_copy_flags`.

<a id="entry-c04c9a80c575ae"></a>

### `is_relative(index: int) → bool`

[copy_transform_modifier_3d.cpp, строка 308](../source/scene/63af40ef0b93e0.html#f30)

Модификаторы `const`

Возвращает `true`, если относительная опция включена в настройке в `index`.

<a id="entry-0789ba25376d74"></a>

### `is_rotation_copying(index: int) → bool`

[copy_transform_modifier_3d.cpp, строка 184](../source/scene/63af40ef0b93e0.html#f14)

Модификаторы `const`

Возвращает `true`, если флаги копирования имеют флаг для поворота в настройке в `index`. См. также `set_copy_flags`.

<a id="entry-dd0e8df7bab3ab"></a>

### `is_scale_copying(index: int) → bool`

[copy_transform_modifier_3d.cpp, строка 200](../source/scene/63af40ef0b93e0.html#f16)

Модификаторы `const`

Возвращает `true`, если флаги копирования имеют флаг для масштаба в настройке в `index`. См. также `set_copy_flags`.

<a id="entry-66fe2e51325e8a"></a>

### `set_additive(index: int, enabled: bool) → void`

[copy_transform_modifier_3d.cpp, строка 314](../source/scene/63af40ef0b93e0.html#f31)

Устанавливает аддитивную опцию в настройке `index` на `enabled`. Это в основном влияет на процесс применения преобразования к `BoneConstraint3D.set_apply_bone`.
Если устанавливает `enabled` на `true`, обработанное преобразование добавляется к позе текущей кости применения.
Если устанавливает `enabled` на `false`, поза текущей кости применения заменяется обработанным преобразованием. Однако если установить `set_relative` на `true`, преобразование выполняется относительно покоя.

<a id="entry-b37ec79a8fb08c"></a>

### `set_axis_flags(index: int, axis_flags: int) → void`

[copy_transform_modifier_3d.cpp, строка 132](../source/scene/63af40ef0b93e0.html#f7)

Аргумент `axis_flags` · Перечисление `CopyTransformModifier3D.AxisFlag` · Битовая маска `true`

Устанавливает флаги для копирования осей. Если флаг действителен, ось копируется.

<a id="entry-77dfce5b891f4a"></a>

### `set_axis_x_enabled(index: int, enabled: bool) → void`

[copy_transform_modifier_3d.cpp, строка 206](../source/scene/63af40ef0b93e0.html#f17)

Если установить `enabled` на `true`, ось X будет скопирована.

<a id="entry-86a7edc657f546"></a>

### `set_axis_x_inverted(index: int, enabled: bool) → void`

[copy_transform_modifier_3d.cpp, строка 254](../source/scene/63af40ef0b93e0.html#f23)

Если установить `enabled` в значение `true`, ось X будет инвертирована.

<a id="entry-7468d97637deba"></a>

### `set_axis_y_enabled(index: int, enabled: bool) → void`

[copy_transform_modifier_3d.cpp, строка 222](../source/scene/63af40ef0b93e0.html#f19)

Если установить `enabled` на `true`, ось Y будет скопирована.

<a id="entry-c33e4b97666355"></a>

### `set_axis_y_inverted(index: int, enabled: bool) → void`

[copy_transform_modifier_3d.cpp, строка 270](../source/scene/63af40ef0b93e0.html#f25)

Если установить `enabled` в значение `true`, ось Y будет инвертирована.

<a id="entry-c58d24edf8a454"></a>

### `set_axis_z_enabled(index: int, enabled: bool) → void`

[copy_transform_modifier_3d.cpp, строка 238](../source/scene/63af40ef0b93e0.html#f21)

Если установить `enabled` на `true`, ось Z будет скопирована.

<a id="entry-ce110b0bb3d460"></a>

### `set_axis_z_inverted(index: int, enabled: bool) → void`

[copy_transform_modifier_3d.cpp, строка 286](../source/scene/63af40ef0b93e0.html#f27)

Если установить `enabled` на `true`, ось Z будет инвертирована.

<a id="entry-6ee251b292d431"></a>

### `set_copy_flags(index: int, copy_flags: int) → void`

[copy_transform_modifier_3d.cpp, строка 119](../source/scene/63af40ef0b93e0.html#f5)

Аргумент `copy_flags` · Перечисление `CopyTransformModifier3D.TransformFlag` · Битовая маска `true`

Устанавливает флаги для обработки операций преобразования. Если флаг действителен, операция преобразования обрабатывается.
**Примечание:** Если вращение допустимо только для одной оси, он учитывает крен допустимой оси. Если вращение допустимо для двух осей, он отменяет крен недопустимой оси.

<a id="entry-c8d1b7e8aab011"></a>

### `set_copy_position(index: int, enabled: bool) → void`

[copy_transform_modifier_3d.cpp, строка 158](../source/scene/63af40ef0b93e0.html#f11)

Если установить `enabled` на `true`, позиция будет скопирована.

<a id="entry-802d763a1d5853"></a>

### `set_copy_rotation(index: int, enabled: bool) → void`

[copy_transform_modifier_3d.cpp, строка 174](../source/scene/63af40ef0b93e0.html#f13)

Если установить `enabled` на `true`, поворот будет скопирован.

<a id="entry-cc6458ffd5cce6"></a>

### `set_copy_scale(index: int, enabled: bool) → void`

[copy_transform_modifier_3d.cpp, строка 190](../source/scene/63af40ef0b93e0.html#f15)

Если установить `enabled` в значение `true`, масштаб будет скопирован.

<a id="entry-b4624bf3599a5a"></a>

### `set_invert_flags(index: int, axis_flags: int) → void`

[copy_transform_modifier_3d.cpp, строка 145](../source/scene/63af40ef0b93e0.html#f9)

Аргумент `axis_flags` · Перечисление `CopyTransformModifier3D.AxisFlag` · Битовая маска `true`

Устанавливает флаги для инвертирования осей. Если флаг действителен, ось копируется.
**Примечание:** Инвертированный масштаб означает обратное число, а не отрицательный масштаб. Например, инвертирование `2.0` означает `0.5`.
**Примечание:** Инвертированное вращение переворачивает элементы кватерниона. Например, инверсия по двум осям перевернет крен каждой оси, а инверсия по трем осям перевернет конечную ориентацию. Однако следует помнить, что переворот только одной оси может вызвать непреднамеренное вращение неперевернутых осей из-за характеристик кватерниона.

<a id="entry-5245f7a7d9fecf"></a>

### `set_relative(index: int, enabled: bool) → void`

[copy_transform_modifier_3d.cpp, строка 302](../source/scene/63af40ef0b93e0.html#f29)

Устанавливает относительную опцию в настройке в `index` на `enabled`.
Если устанавливает `enabled` на `true`, извлеченное и применяемое преобразование является относительным к остальному.
Если устанавливает `enabled` на `false`, извлеченное преобразование является абсолютным.

## Свойства

<a id="entry-f5c856618210e4"></a>

### `setting_count`

Тип `int` · Запись `set_setting_count` · Чтение `get_setting_count` · По умолчанию `0`

Количество настроек в модификаторе.

## Константы и перечисления

<a id="entry-780f398d706780"></a>

### `TRANSFORM_FLAG_POSITION`

Значение `1` · Перечисление `TransformFlag` · Битовая маска `true`

Если установлено, позволяет копировать позицию.

<a id="entry-3a8a6a89a140ba"></a>

### `TRANSFORM_FLAG_ROTATION`

Значение `2` · Перечисление `TransformFlag` · Битовая маска `true`

Если установлено, позволяет копировать поворот.

<a id="entry-ba659d1d34b26b"></a>

### `TRANSFORM_FLAG_SCALE`

Значение `4` · Перечисление `TransformFlag` · Битовая маска `true`

Если установлено, позволяет копировать масштаб.

<a id="entry-6fc7f15d121af5"></a>

### `TRANSFORM_FLAG_ALL`

Значение `7` · Перечисление `TransformFlag` · Битовая маска `true`

Если установлено, позволяет копировать положение/поворот/масштаб.

<a id="entry-dd17bcc6021098"></a>

### `AXIS_FLAG_X`

Значение `1` · Перечисление `AxisFlag` · Битовая маска `true`

Если установлено, позволяет обрабатывать ось X.

<a id="entry-a3bfe067a0e6e7"></a>

### `AXIS_FLAG_Y`

Значение `2` · Перечисление `AxisFlag` · Битовая маска `true`

Если установлено, позволяет обрабатывать ось Y.

<a id="entry-10687964313842"></a>

### `AXIS_FLAG_Z`

Значение `4` · Перечисление `AxisFlag` · Битовая маска `true`

Если установлено, позволяет обрабатывать ось Z.

<a id="entry-626c998b940ca9"></a>

### `AXIS_FLAG_ALL`

Значение `7` · Перечисление `AxisFlag` · Битовая маска `true`

Если установлено, позволяет обрабатывать все оси.

## Реализация в исходниках

- [scene/3d/copy_transform_modifier_3d.cpp](../source/scene/63af40ef0b93e0.html)
