# ConvertTransformModifier3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [BoneConstraint3D](type-BoneConstraint3D.md) → [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ConvertTransformModifier3D.xml)

[SkeletonModifier3D](type-SkeletonModifier3D.md), который применяет преобразование к кости, преобразованной из ссылки.

Примените скопированную трансформацию набора костей, полученное `BoneConstraint3D.set_reference_bone`, к набору костей, полученному методом `BoneConstraint3D.set_apply_bone`, относительно определенной оси с переназначением с некоторыми параметрами.
Существует 4 способа применения преобразования, в зависимости от комбинации методов [set_relative] и [set_additive].
**Относительное + Аддитивное:**
- Извлеките опорную позу относительно остальных и добавьте ее к позе применяемой кости.
**Относительное + Неаддитивное:**
- Извлеките опорную позу относительно остальных и добавьте ее к остальной части применяемой кости.
**Не относительное + Аддитивное:**
- Извлеките опорную позу абсолютно и добавьте ее к позе применяемой кости.
**Не относительное + Не аддитивное:**
- Извлекаем эталонную позу абсолютно, и поза применяемой кости заменяется ею.
**Примечание:** Опция относительного доступа доступна только в случае, если `BoneConstraint3D.get_reference_type` равен `BoneConstraint3D.REFERENCE_TYPE_BONE`. См. также `BoneConstraint3D.ReferenceType`.
**Примечание:** Если поворот превышает `180` градусов с ограниченными осями, может произойти переворачивание.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-031d83f19db431"></a>

### `get_apply_axis(index: int) → int`

[convert_transform_modifier_3d.cpp, строка 204](../source/scene/5e4e276424d215.html#f8)

Модификаторы `const`

Перечисление результата `Vector3.Axis`

Возвращает ось преобразования назначения переназначения.

<a id="entry-9915f675b0bb6f"></a>

### `get_apply_range_max(index: int) → float`

[convert_transform_modifier_3d.cpp, строка 228](../source/scene/5e4e276424d215.html#f12)

Модификаторы `const`

Возвращает максимальное значение диапазона назначения переназначения.

<a id="entry-03b642f7b616da"></a>

### `get_apply_range_min(index: int) → float`

[convert_transform_modifier_3d.cpp, строка 216](../source/scene/5e4e276424d215.html#f10)

Модификаторы `const`

Возвращает минимальное значение диапазона назначения переназначения.

<a id="entry-5feac38f20c590"></a>

### `get_apply_transform_mode(index: int) → int`

[convert_transform_modifier_3d.cpp, строка 192](../source/scene/5e4e276424d215.html#f6)

Модификаторы `const`

Перечисление результата `ConvertTransformModifier3D.TransformMode`

Возвращает операцию преобразования назначения переназначения.

<a id="entry-ed28b5b3edd462"></a>

### `get_reference_axis(index: int) → int`

[convert_transform_modifier_3d.cpp, строка 253](../source/scene/5e4e276424d215.html#f16)

Модификаторы `const`

Перечисление результата `Vector3.Axis`

Возвращает ось исходного преобразования переназначения.

<a id="entry-07c63b9fe6de19"></a>

### `get_reference_range_max(index: int) → float`

[convert_transform_modifier_3d.cpp, строка 277](../source/scene/5e4e276424d215.html#f20)

Модификаторы `const`

Возвращает максимальное значение исходного диапазона переназначения.

<a id="entry-70b01afb0f0505"></a>

### `get_reference_range_min(index: int) → float`

[convert_transform_modifier_3d.cpp, строка 265](../source/scene/5e4e276424d215.html#f18)

Модификаторы `const`

Возвращает минимальное значение исходного диапазона переназначения.

<a id="entry-9eae36bf484366"></a>

### `get_reference_transform_mode(index: int) → int`

[convert_transform_modifier_3d.cpp, строка 241](../source/scene/5e4e276424d215.html#f14)

Модификаторы `const`

Перечисление результата `ConvertTransformModifier3D.TransformMode`

Возвращает операцию перераспределения исходного преобразования.

<a id="entry-6b83ecca036176"></a>

### `is_additive(index: int) → bool`

[convert_transform_modifier_3d.cpp, строка 301](../source/scene/5e4e276424d215.html#f24)

Модификаторы `const`

Возвращает `true`, если в настройке `index` включена опция добавления.

<a id="entry-c04c9a80c575ae"></a>

### `is_relative(index: int) → bool`

[convert_transform_modifier_3d.cpp, строка 289](../source/scene/5e4e276424d215.html#f22)

Модификаторы `const`

Возвращает `true`, если относительная опция включена в настройке в `index`.

<a id="entry-66fe2e51325e8a"></a>

### `set_additive(index: int, enabled: bool) → void`

[convert_transform_modifier_3d.cpp, строка 295](../source/scene/5e4e276424d215.html#f23)

Устанавливает аддитивную опцию в настройке `index` на `enabled`. Это в основном влияет на процесс применения преобразования к `BoneConstraint3D.set_apply_bone`.
Если устанавливает `enabled` на `true`, обработанное преобразование добавляется к позе текущей кости применения.
Если устанавливает `enabled` на `false`, поза текущей кости применения заменяется обработанным преобразованием. Однако если установить `set_relative` на `true`, преобразование выполняется относительно покоя.

<a id="entry-87fe2d093281d8"></a>

### `set_apply_axis(index: int, axis: int) → void`

[convert_transform_modifier_3d.cpp, строка 198](../source/scene/5e4e276424d215.html#f7)

Аргумент `axis` · Перечисление `Vector3.Axis`

Устанавливает ось преобразования назначения переназначения.

<a id="entry-a80bd4e5bb9ffc"></a>

### `set_apply_range_max(index: int, range_max: float) → void`

[convert_transform_modifier_3d.cpp, строка 222](../source/scene/5e4e276424d215.html#f11)

Устанавливает максимальное значение диапазона назначения переназначения.

<a id="entry-5287f0a4f6117e"></a>

### `set_apply_range_min(index: int, range_min: float) → void`

[convert_transform_modifier_3d.cpp, строка 210](../source/scene/5e4e276424d215.html#f9)

Устанавливает минимальное значение диапазона назначения переназначения.

<a id="entry-813fd537f2200b"></a>

### `set_apply_transform_mode(index: int, transform_mode: int) → void`

[convert_transform_modifier_3d.cpp, строка 185](../source/scene/5e4e276424d215.html#f5)

Аргумент `transform_mode` · Перечисление `ConvertTransformModifier3D.TransformMode`

Устанавливает операцию преобразования назначения переназначения.

<a id="entry-98d1c71b182450"></a>

### `set_reference_axis(index: int, axis: int) → void`

[convert_transform_modifier_3d.cpp, строка 247](../source/scene/5e4e276424d215.html#f15)

Аргумент `axis` · Перечисление `Vector3.Axis`

Устанавливает ось исходного преобразования переназначения.

<a id="entry-5ece83bb432b0f"></a>

### `set_reference_range_max(index: int, range_max: float) → void`

[convert_transform_modifier_3d.cpp, строка 271](../source/scene/5e4e276424d215.html#f19)

Устанавливает максимальное значение диапазона источника переназначения.

<a id="entry-d9029b56cad337"></a>

### `set_reference_range_min(index: int, range_min: float) → void`

[convert_transform_modifier_3d.cpp, строка 259](../source/scene/5e4e276424d215.html#f17)

Устанавливает минимальное значение диапазона источника переназначения.

<a id="entry-2046588669b969"></a>

### `set_reference_transform_mode(index: int, transform_mode: int) → void`

[convert_transform_modifier_3d.cpp, строка 234](../source/scene/5e4e276424d215.html#f13)

Аргумент `transform_mode` · Перечисление `ConvertTransformModifier3D.TransformMode`

Устанавливает операцию преобразования источника переназначения.

<a id="entry-5245f7a7d9fecf"></a>

### `set_relative(index: int, enabled: bool) → void`

[convert_transform_modifier_3d.cpp, строка 283](../source/scene/5e4e276424d215.html#f21)

Устанавливает относительную опцию в настройке в `index` на `enabled`.
Если устанавливает `enabled` на `true`, извлеченное и применяемое преобразование является относительным к остальному.
Если устанавливает `enabled` на `false`, извлеченное преобразование является абсолютным.

## Свойства

<a id="entry-f5c856618210e4"></a>

### `setting_count`

Тип `int` · Запись `set_setting_count` · Чтение `get_setting_count` · По умолчанию `0`

Количество настроек в модификаторе.

## Константы и перечисления

<a id="entry-27f73c234210ea"></a>

### `TRANSFORM_MODE_POSITION`

Значение `0` · Перечисление `TransformMode`

Конвертировать с позицией. Перенести разницу.

<a id="entry-b36490d0fe7eae"></a>

### `TRANSFORM_MODE_ROTATION`

Значение `1` · Перечисление `TransformMode`

Конвертировать с вращением. Угол — это крен для указанной оси.

<a id="entry-8f5ddac93feb33"></a>

### `TRANSFORM_MODE_SCALE`

Значение `2` · Перечисление `TransformMode`

Конвертировать с масштабом. Переносит отношение, а не разницу.

## Реализация в исходниках

- [scene/3d/convert_transform_modifier_3d.cpp](../source/scene/5e4e276424d215.html)
