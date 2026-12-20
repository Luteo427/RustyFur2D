# LookAtModifier3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/LookAtModifier3D.xml)

[LookAtModifier3D](type-LookAtModifier3D.md) вращает кость, чтобы смотреть на цель.

Этот [SkeletonModifier3D](type-SkeletonModifier3D.md) вращает кость, чтобы она смотрела на цель. Это полезно для вращения головы персонажа, чтобы он смотрел на игрока, вращения башни, чтобы она смотрела на цель, или в любом другом случае, когда вы хотите заставить кость вращаться в сторону чего-то быстро и легко.
При применении нескольких [LookAtModifier3D](type-LookAtModifier3D.md), [LookAtModifier3D](type-LookAtModifier3D.md) назначенный родительской кости, должен быть помещен выше [LookAtModifier3D](type-LookAtModifier3D.md), назначенного дочерней кости в списке, чтобы результаты дочерней кости были правильными.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-1a3a400e9df9e5"></a>

### `get_interpolation_remaining() → float`

[look_at_modifier_3d.cpp, строка 391](../source/scene/81dbc925cb23f8.html#f64)

Модификаторы `const`

Возвращает оставшиеся секунды временной интерполяции.

<a id="entry-7ed5c4e9d63c8e"></a>

### `is_interpolating() → bool`

[look_at_modifier_3d.cpp, строка 395](../source/scene/81dbc925cb23f8.html#f65)

Модификаторы `const`

Возвращает `true`, если выполняется интерполяция на основе времени. Если `true`, это эквивалентно `get_interpolation_remaining`, возвращающему `0.0`. 
Это полезно для определения того, можно ли безопасно удалить [LookAtModifier3D](type-LookAtModifier3D.md).

<a id="entry-497f52e7b11d87"></a>

### `is_target_within_limitation() → bool`

[look_at_modifier_3d.cpp, строка 387](../source/scene/81dbc925cb23f8.html#f63)

Модификаторы `const`

Возвращает, находится ли цель в пределах ограничений угла. Это полезно для отмены установки `target_node`, когда цель находится вне ограничений угла.
**Примечание:** Значение обновляется после `SkeletonModifier3D._process_modification`. Для корректного получения этого значения мы рекомендуем использовать сигнал `SkeletonModifier3D.modification_processed`.

## Свойства

<a id="entry-37bb8571579fe5"></a>

### `bone`

Тип `int` · Запись `set_bone` · Чтение `get_bone` · По умолчанию `-1`

Индекс `bone_name` в родительском [Skeleton3D](type-Skeleton3D.md).

<a id="entry-b103cf530d9301"></a>

### `bone_name`

Тип `String` · Запись `set_bone_name` · Чтение `get_bone_name` · По умолчанию `""`

Имя кости [Skeleton3D](type-Skeleton3D.md), с которой будет работать модификация.

<a id="entry-76d08c74ccf61e"></a>

### `duration`

Тип `float` · Запись `set_duration` · Чтение `get_duration` · По умолчанию `0.0`

Длительность интерполяции на основе времени. Интерполяция запускается в следующих случаях:
- При изменении целевого узла
- При перевороте оси из-за ограничения угла
**Примечание:** Переворот происходит, когда цель находится за пределами ограничения угла, а внутренне вычисленная вторичная ось вращения прямого вектора переворачивается. Визуально это происходит, когда цель находится за пределами ограничения угла и пересекает плоскость `forward_axis` и `primary_rotation_axis`.

<a id="entry-748f651822a8d4"></a>

### `ease_type`

Тип `int` · Запись `set_ease_type` · Чтение `get_ease_type` · Перечисление `Tween.EaseType` · По умолчанию `0`

Тип интерполяции на основе времени. См. также `Tween.EaseType`.

<a id="entry-893643378fcd1c"></a>

### `forward_axis`

Тип `int` · Запись `set_forward_axis` · Чтение `get_forward_axis` · Перечисление `SkeletonModifier3D.BoneAxis` · По умолчанию `4`

Передняя ось кости. Этот [SkeletonModifier3D](type-SkeletonModifier3D.md) изменяет кость так, чтобы эта ось указывала на `target_node`.

<a id="entry-08e151da8a7246"></a>

### `origin_bone`

Тип `int` · Запись `set_origin_bone` · Чтение `get_origin_bone`

Индекс `origin_bone_name` в родительском [Skeleton3D](type-Skeleton3D.md).

<a id="entry-bfd651b3d69110"></a>

### `origin_bone_name`

Тип `String` · Запись `set_origin_bone_name` · Чтение `get_origin_bone_name`

Если `origin_from` равен `ORIGIN_FROM_SPECIFIC_BONE`, то в качестве начала координат используется указанное для него глобальное положение позы кости.

<a id="entry-aa90f38782e0b3"></a>

### `origin_external_node`

Тип `NodePath` · Запись `set_origin_external_node` · Чтение `get_origin_external_node`

Если `origin_from` равен `ORIGIN_FROM_EXTERNAL_NODE`, то в качестве начала координат используется указанная для него глобальная позиция [Node3D](type-Node3D.md).

<a id="entry-f58ecdd4d2c2b0"></a>

### `origin_from`

Тип `int` · Запись `set_origin_from` · Чтение `get_origin_from` · Перечисление `LookAtModifier3D.OriginFrom` · По умолчанию `0`

Это значение определяет, из какого источника извлекается значение для использования при расчете прямого вектора.

<a id="entry-dc5fe487db50dd"></a>

### `origin_offset`

Тип `Vector3` · Запись `set_origin_offset` · Чтение `get_origin_offset` · По умолчанию `Vector3(0, 0, 0)`

Смещение начала позы кости. Сопоставление начала по смещению полезно в случаях, когда несколько костей должны всегда смотреть в одном направлении, например, глаза.
**Примечание:** Это значение указывает локальное положение объекта, заданного в `origin_from`.

<a id="entry-464254585620d9"></a>

### `origin_safe_margin`

Тип `float` · Запись `set_origin_safe_margin` · Чтение `get_origin_safe_margin` · По умолчанию `0.1`

Если цель движется слишком близко к началу координат, чем это значение, используется временная интерполяция, даже если цель находится в пределах угловых ограничений, чтобы не допустить слишком высокого значения угловой скорости.

<a id="entry-178d47ad7199b3"></a>

### `primary_damp_threshold`

Тип `float` · Запись `set_primary_damp_threshold` · Чтение `get_primary_damp_threshold`

Порог для начала демпфирования для `primary_limit_angle`. Он обеспечивает нелинейную (b-сплайн) интерполяцию, позволяя ему чувствовать большее сопротивление, чем больше он вращается к пределу края. Это полезно для моделирования пределов человеческого движения.
Если `1.0`, демпфирование не выполняется. Если `0.0`, демпфирование выполняется всегда.

<a id="entry-e9de4e2fa8bfd8"></a>

### `primary_limit_angle`

Тип `float` · Запись `set_primary_limit_angle` · Чтение `get_primary_limit_angle`

Предельный угол основного вращения, когда `symmetry_limitation` равно `true`, в радианах.

<a id="entry-cde4595238836f"></a>

### `primary_negative_damp_threshold`

Тип `float` · Запись `set_primary_negative_damp_threshold` · Чтение `get_primary_negative_damp_threshold`

Пороговое значение для начала демпфирования для `primary_negative_limit_angle`.

<a id="entry-7d27b788286b7f"></a>

### `primary_negative_limit_angle`

Тип `float` · Запись `set_primary_negative_limit_angle` · Чтение `get_primary_negative_limit_angle`

Предельный угол отрицательной стороны основного вращения, когда `symmetry_limitation` равно `false`, в радианах.

<a id="entry-41a84e80e7dafa"></a>

### `primary_positive_damp_threshold`

Тип `float` · Запись `set_primary_positive_damp_threshold` · Чтение `get_primary_positive_damp_threshold`

Пороговое значение для начала демпфирования для `primary_positive_limit_angle`.

<a id="entry-9cea37b3f54d19"></a>

### `primary_positive_limit_angle`

Тип `float` · Запись `set_primary_positive_limit_angle` · Чтение `get_primary_positive_limit_angle`

Предельный угол положительной стороны основного вращения, когда `symmetry_limitation` равно `false`, в радианах.

<a id="entry-bacaa8aa645c47"></a>

### `primary_rotation_axis`

Тип `int` · Запись `set_primary_rotation_axis` · Чтение `get_primary_rotation_axis` · Перечисление `Vector3.Axis` · По умолчанию `1`

Ось первого вращения. Этот [SkeletonModifier3D](type-SkeletonModifier3D.md) работает, компонуя вращение по углам Эйлера, чтобы предотвратить вращение `forward_axis`.

<a id="entry-47a3244ffb121a"></a>

### `relative`

Тип `bool` · Запись `set_relative` · Чтение `is_relative` · По умолчанию `false`

Относительная опция. Если `true`, вращение применяется относительно позы. Если `false`, вращение применяется относительно остального. Это означает замену текущей позы результатом [LookAtModifier3D](type-LookAtModifier3D.md).
**Примечание:** Эта опция влияет на базовый угол для `use_angle_limitation`. Поскольку [LookAtModifier3D](type-LookAtModifier3D.md) в значительной степени основан на вращении Эйлера, ось, определяющая ограничение, и фактическое вращение тесно связаны.

<a id="entry-72ae259063747e"></a>

### `secondary_damp_threshold`

Тип `float` · Запись `set_secondary_damp_threshold` · Чтение `get_secondary_damp_threshold`

Пороговое значение для начала демпфирования `secondary_limit_angle`.

<a id="entry-4f8783f6b01831"></a>

### `secondary_limit_angle`

Тип `float` · Запись `set_secondary_limit_angle` · Чтение `get_secondary_limit_angle`

Предельный угол вторичного вращения, когда `symmetry_limitation` равно `true`, в радианах.

<a id="entry-a761796c76129d"></a>

### `secondary_negative_damp_threshold`

Тип `float` · Запись `set_secondary_negative_damp_threshold` · Чтение `get_secondary_negative_damp_threshold`

Пороговое значение для начала демпфирования `secondary_negative_limit_angle`.

<a id="entry-c8f436728e6d8c"></a>

### `secondary_negative_limit_angle`

Тип `float` · Запись `set_secondary_negative_limit_angle` · Чтение `get_secondary_negative_limit_angle`

Предельный угол отрицательной стороны вторичного вращения, когда `symmetry_limitation` равно `false`, в радианах.

<a id="entry-708b0b8d321b5a"></a>

### `secondary_positive_damp_threshold`

Тип `float` · Запись `set_secondary_positive_damp_threshold` · Чтение `get_secondary_positive_damp_threshold`

Пороговое значение для начала демпфирования для `secondary_positive_limit_angle`.

<a id="entry-ab74a9f9a8dedf"></a>

### `secondary_positive_limit_angle`

Тип `float` · Запись `set_secondary_positive_limit_angle` · Чтение `get_secondary_positive_limit_angle`

Предельный угол положительной стороны вторичного вращения, когда `symmetry_limitation` равно `false`, в радианах.

<a id="entry-04fe213f0ceecb"></a>

### `symmetry_limitation`

Тип `bool` · Запись `set_symmetry_limitation` · Чтение `is_limitation_symmetry`

Если `true`, ограничения распространяются от кости симметрично.
Если `false`, ограничение можно указать отдельно для каждой стороны костной опоры.

<a id="entry-981552baf48296"></a>

### `target_node`

Тип `NodePath` · Запись `set_target_node` · Чтение `get_target_node` · По умолчанию `NodePath("")`

[NodePath](type-NodePath.md) к узлу, который является целью для модификации look at. Этот узел — то, к чему модификация будет поворачивать кость.

<a id="entry-47663d801e11ad"></a>

### `transition_type`

Тип `int` · Запись `set_transition_type` · Чтение `get_transition_type` · Перечисление `Tween.TransitionType` · По умолчанию `0`

Тип перехода временной интерполяции. См. также `Tween.TransitionType`.

<a id="entry-aea6611e178148"></a>

### `use_angle_limitation`

Тип `bool` · Запись `set_use_angle_limitation` · Чтение `is_using_angle_limitation` · По умолчанию `false`

Если `true`, ограничивается величина вращения. Например, это помогает предотвратить вращение шеи персонажа на 360 градусов.
**Примечание:** Как и в случае с [AnimationTree](type-AnimationTree.md), предоставляется интерполяция, которая отдает предпочтение `Skeleton3D.get_bone_rest` или `Skeleton3D.get_bone_pose` в зависимости от параметра `relative`. Это означает, что в некоторых случаях интерполяция не выбирает кратчайший путь.
**Примечание:** Некоторые значения для `transition_type` (такие как `Tween.TRANS_BACK`, `Tween.TRANS_ELASTIC` и `Tween.TRANS_SPRING`) могут превышать ограничения. Если интерполяция происходит при превышении ограничений, результат может не соответствовать положению кости.

<a id="entry-86a6415f1158db"></a>

### `use_secondary_rotation`

Тип `bool` · Запись `set_use_secondary_rotation` · Чтение `is_using_secondary_rotation` · По умолчанию `true`

Если `true`, обеспечивает вращение по двум осям.

## Константы и перечисления

<a id="entry-821718e3db9d61"></a>

### `ORIGIN_FROM_SELF`

Значение `0` · Перечисление `OriginFrom`

В качестве исходного положения используется положение покоя кости, указанное в `bone`.

<a id="entry-09fe7a33d6407b"></a>

### `ORIGIN_FROM_SPECIFIC_BONE`

Значение `1` · Перечисление `OriginFrom`

Глобальная позиция позы кости, указанная в `origin_bone`, используется в качестве начала координат.
**Примечание:** Рекомендуется выбирать только родительскую кость, если вы не знакомы с процессом обработки костей. Указанная поза кости во время обработки [LookAtModifier3D](type-LookAtModifier3D.md) используется в качестве ссылки. Другими словами, если вы указываете дочернюю кость, а [LookAtModifier3D](type-LookAtModifier3D.md) заставляет дочернюю кость двигаться, визуализированный результат и направление не будут совпадать.

<a id="entry-d8eba30b23f538"></a>

### `ORIGIN_FROM_EXTERNAL_NODE`

Значение `2` · Перечисление `OriginFrom`

Глобальное положение [Node3D](type-Node3D.md), указанное в `origin_external_node`, используется в качестве начала координат.
**Примечание:** То же, что и `ORIGIN_FROM_SPECIFIC_BONE`, при указании [BoneAttachment3D](type-BoneAttachment3D.md) с назначенной дочерней костью, визуализированный результат и направление не будут совпадать.

## Дополнительные методы в дампе Windows

<a id="entry-10ccb2e9e70ac7"></a>

### `set_target_node(target_node: NodePath) → void`

[look_at_modifier_3d.cpp, строка 158](../source/scene/81dbc925cb23f8.html#f15)

Записывает значение свойства `target_node`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59a457204b4886"></a>

### `get_target_node() → NodePath`

[look_at_modifier_3d.cpp, строка 168](../source/scene/81dbc925cb23f8.html#f16)

Возвращает значение свойства `target_node`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4c37a6f38483e6"></a>

### `set_bone_name(bone_name: String) → void`

[look_at_modifier_3d.cpp, строка 94](../source/scene/81dbc925cb23f8.html#f3)

Записывает значение свойства `bone_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0be24c1729c139"></a>

### `get_bone_name() → String`

[look_at_modifier_3d.cpp, строка 102](../source/scene/81dbc925cb23f8.html#f4)

Возвращает значение свойства `bone_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aced536146ca3d"></a>

### `set_bone(bone: int) → void`

[look_at_modifier_3d.cpp, строка 106](../source/scene/81dbc925cb23f8.html#f5)

Записывает значение свойства `bone`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a48274cf0d2bdb"></a>

### `get_bone() → int`

[look_at_modifier_3d.cpp, строка 119](../source/scene/81dbc925cb23f8.html#f6)

Возвращает значение свойства `bone`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bdd89991d0e1aa"></a>

### `set_forward_axis(forward_axis: enum::SkeletonModifier3D.BoneAxis) → void`

[look_at_modifier_3d.cpp, строка 123](../source/scene/81dbc925cb23f8.html#f7)

Записывает значение свойства `forward_axis`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-86ae9e92d71c5e"></a>

### `get_forward_axis() → enum::SkeletonModifier3D.BoneAxis`

[look_at_modifier_3d.cpp, строка 128](../source/scene/81dbc925cb23f8.html#f8)

Возвращает значение свойства `forward_axis`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-04ae01b9152f93"></a>

### `set_primary_rotation_axis(axis: enum::Vector3.Axis) → void`

[look_at_modifier_3d.cpp, строка 132](../source/scene/81dbc925cb23f8.html#f9)

Записывает значение свойства `primary_rotation_axis`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a98d75e4445aaf"></a>

### `get_primary_rotation_axis() → enum::Vector3.Axis`

[look_at_modifier_3d.cpp, строка 137](../source/scene/81dbc925cb23f8.html#f10)

Возвращает значение свойства `primary_rotation_axis`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-85442c8782da7d"></a>

### `set_use_secondary_rotation(enabled: bool) → void`

[look_at_modifier_3d.cpp, строка 141](../source/scene/81dbc925cb23f8.html#f11)

Записывает значение свойства `use_secondary_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-79d4ddd706b3f9"></a>

### `is_using_secondary_rotation() → bool`

[look_at_modifier_3d.cpp, строка 146](../source/scene/81dbc925cb23f8.html#f12)

Возвращает значение свойства `use_secondary_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-141efddfd77441"></a>

### `set_relative(enabled: bool) → void`

[look_at_modifier_3d.cpp, строка 150](../source/scene/81dbc925cb23f8.html#f13)

Записывает значение свойства `relative`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8d9782493c4554"></a>

### `is_relative() → bool`

[look_at_modifier_3d.cpp, строка 154](../source/scene/81dbc925cb23f8.html#f14)

Возвращает значение свойства `relative`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-792f0ee99deed1"></a>

### `set_origin_safe_margin(margin: float) → void`

[look_at_modifier_3d.cpp, строка 231](../source/scene/81dbc925cb23f8.html#f27)

Записывает значение свойства `origin_safe_margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c3dddc8dd55f77"></a>

### `get_origin_safe_margin() → float`

[look_at_modifier_3d.cpp, строка 235](../source/scene/81dbc925cb23f8.html#f28)

Возвращает значение свойства `origin_safe_margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6f76e29635e95f"></a>

### `set_origin_from(origin_from: enum::LookAtModifier3D.OriginFrom) → void`

[look_at_modifier_3d.cpp, строка 174](../source/scene/81dbc925cb23f8.html#f17)

Записывает значение свойства `origin_from`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3f4d647eb5cb90"></a>

### `get_origin_from() → enum::LookAtModifier3D.OriginFrom`

[look_at_modifier_3d.cpp, строка 179](../source/scene/81dbc925cb23f8.html#f18)

Возвращает значение свойства `origin_from`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-33222c7eb37258"></a>

### `set_origin_bone_name(bone_name: String) → void`

[look_at_modifier_3d.cpp, строка 183](../source/scene/81dbc925cb23f8.html#f19)

Записывает значение свойства `origin_bone_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-32705eae1ae9e1"></a>

### `get_origin_bone_name() → String`

[look_at_modifier_3d.cpp, строка 191](../source/scene/81dbc925cb23f8.html#f20)

Возвращает значение свойства `origin_bone_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c1d4d6980e08d2"></a>

### `set_origin_bone(bone: int) → void`

[look_at_modifier_3d.cpp, строка 195](../source/scene/81dbc925cb23f8.html#f21)

Записывает значение свойства `origin_bone`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0de341634693af"></a>

### `get_origin_bone() → int`

[look_at_modifier_3d.cpp, строка 208](../source/scene/81dbc925cb23f8.html#f22)

Возвращает значение свойства `origin_bone`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b5eb6d299986b7"></a>

### `set_origin_external_node(external_node: NodePath) → void`

[look_at_modifier_3d.cpp, строка 212](../source/scene/81dbc925cb23f8.html#f23)

Записывает значение свойства `origin_external_node`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cfff0346eabd7b"></a>

### `get_origin_external_node() → NodePath`

[look_at_modifier_3d.cpp, строка 219](../source/scene/81dbc925cb23f8.html#f24)

Возвращает значение свойства `origin_external_node`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-286261978118c8"></a>

### `set_origin_offset(offset: Vector3) → void`

[look_at_modifier_3d.cpp, строка 223](../source/scene/81dbc925cb23f8.html#f25)

Записывает значение свойства `origin_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ba407a544e1cf3"></a>

### `get_origin_offset() → Vector3`

[look_at_modifier_3d.cpp, строка 227](../source/scene/81dbc925cb23f8.html#f26)

Возвращает значение свойства `origin_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b4a2d814a586cd"></a>

### `set_duration(duration: float) → void`

[look_at_modifier_3d.cpp, строка 241](../source/scene/81dbc925cb23f8.html#f29)

Записывает значение свойства `duration`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-470b3bf8378190"></a>

### `get_duration() → float`

[look_at_modifier_3d.cpp, строка 251](../source/scene/81dbc925cb23f8.html#f30)

Возвращает значение свойства `duration`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e05fe597acd8d6"></a>

### `set_transition_type(transition_type: enum::Tween.TransitionType) → void`

[look_at_modifier_3d.cpp, строка 255](../source/scene/81dbc925cb23f8.html#f31)

Записывает значение свойства `transition_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-12163ab3d353f5"></a>

### `get_transition_type() → enum::Tween.TransitionType`

[look_at_modifier_3d.cpp, строка 259](../source/scene/81dbc925cb23f8.html#f32)

Возвращает значение свойства `transition_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9d32eb537b8b5d"></a>

### `set_ease_type(ease_type: enum::Tween.EaseType) → void`

[look_at_modifier_3d.cpp, строка 263](../source/scene/81dbc925cb23f8.html#f33)

Записывает значение свойства `ease_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fd2948afba0f1d"></a>

### `get_ease_type() → enum::Tween.EaseType`

[look_at_modifier_3d.cpp, строка 267](../source/scene/81dbc925cb23f8.html#f34)

Возвращает значение свойства `ease_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-72dae8e445364c"></a>

### `set_use_angle_limitation(enabled: bool) → void`

[look_at_modifier_3d.cpp, строка 273](../source/scene/81dbc925cb23f8.html#f35)

Записывает значение свойства `use_angle_limitation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8b825a9ccb7cad"></a>

### `is_using_angle_limitation() → bool`

[look_at_modifier_3d.cpp, строка 278](../source/scene/81dbc925cb23f8.html#f36)

Возвращает значение свойства `use_angle_limitation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b3ffb6194e5e1d"></a>

### `set_symmetry_limitation(enabled: bool) → void`

[look_at_modifier_3d.cpp, строка 282](../source/scene/81dbc925cb23f8.html#f37)

Записывает значение свойства `symmetry_limitation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6ba3db1c54ea4e"></a>

### `is_limitation_symmetry() → bool`

[look_at_modifier_3d.cpp, строка 287](../source/scene/81dbc925cb23f8.html#f38)

Возвращает значение свойства `symmetry_limitation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-47077556057c26"></a>

### `set_primary_limit_angle(angle: float) → void`

[look_at_modifier_3d.cpp, строка 291](../source/scene/81dbc925cb23f8.html#f39)

Записывает значение свойства `primary_limit_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3dc7b97b5b6ee4"></a>

### `get_primary_limit_angle() → float`

[look_at_modifier_3d.cpp, строка 295](../source/scene/81dbc925cb23f8.html#f40)

Возвращает значение свойства `primary_limit_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d81dce87ebcea3"></a>

### `set_primary_damp_threshold(power: float) → void`

[look_at_modifier_3d.cpp, строка 299](../source/scene/81dbc925cb23f8.html#f41)

Записывает значение свойства `primary_damp_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2f07bd4a7ea7d3"></a>

### `get_primary_damp_threshold() → float`

[look_at_modifier_3d.cpp, строка 303](../source/scene/81dbc925cb23f8.html#f42)

Возвращает значение свойства `primary_damp_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6e9ae290e956a0"></a>

### `set_primary_positive_limit_angle(angle: float) → void`

[look_at_modifier_3d.cpp, строка 307](../source/scene/81dbc925cb23f8.html#f43)

Записывает значение свойства `primary_positive_limit_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6c3e6a71e51ef"></a>

### `get_primary_positive_limit_angle() → float`

[look_at_modifier_3d.cpp, строка 311](../source/scene/81dbc925cb23f8.html#f44)

Возвращает значение свойства `primary_positive_limit_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6442f8154a6615"></a>

### `set_primary_positive_damp_threshold(power: float) → void`

[look_at_modifier_3d.cpp, строка 315](../source/scene/81dbc925cb23f8.html#f45)

Записывает значение свойства `primary_positive_damp_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e009a6c6a0041e"></a>

### `get_primary_positive_damp_threshold() → float`

[look_at_modifier_3d.cpp, строка 319](../source/scene/81dbc925cb23f8.html#f46)

Возвращает значение свойства `primary_positive_damp_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e26c27b36c0064"></a>

### `set_primary_negative_limit_angle(angle: float) → void`

[look_at_modifier_3d.cpp, строка 323](../source/scene/81dbc925cb23f8.html#f47)

Записывает значение свойства `primary_negative_limit_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-840dfa9c419174"></a>

### `get_primary_negative_limit_angle() → float`

[look_at_modifier_3d.cpp, строка 327](../source/scene/81dbc925cb23f8.html#f48)

Возвращает значение свойства `primary_negative_limit_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8bff142332bf4b"></a>

### `set_primary_negative_damp_threshold(power: float) → void`

[look_at_modifier_3d.cpp, строка 331](../source/scene/81dbc925cb23f8.html#f49)

Записывает значение свойства `primary_negative_damp_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4495286715065e"></a>

### `get_primary_negative_damp_threshold() → float`

[look_at_modifier_3d.cpp, строка 335](../source/scene/81dbc925cb23f8.html#f50)

Возвращает значение свойства `primary_negative_damp_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-96dc035007a831"></a>

### `set_secondary_limit_angle(angle: float) → void`

[look_at_modifier_3d.cpp, строка 339](../source/scene/81dbc925cb23f8.html#f51)

Записывает значение свойства `secondary_limit_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-688ecc7e5b9435"></a>

### `get_secondary_limit_angle() → float`

[look_at_modifier_3d.cpp, строка 343](../source/scene/81dbc925cb23f8.html#f52)

Возвращает значение свойства `secondary_limit_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fb4ce9469075b3"></a>

### `set_secondary_damp_threshold(power: float) → void`

[look_at_modifier_3d.cpp, строка 347](../source/scene/81dbc925cb23f8.html#f53)

Записывает значение свойства `secondary_damp_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-18ce3e46c3327b"></a>

### `get_secondary_damp_threshold() → float`

[look_at_modifier_3d.cpp, строка 351](../source/scene/81dbc925cb23f8.html#f54)

Возвращает значение свойства `secondary_damp_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8b185b02a70304"></a>

### `set_secondary_positive_limit_angle(angle: float) → void`

[look_at_modifier_3d.cpp, строка 355](../source/scene/81dbc925cb23f8.html#f55)

Записывает значение свойства `secondary_positive_limit_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5ab52ee1976f79"></a>

### `get_secondary_positive_limit_angle() → float`

[look_at_modifier_3d.cpp, строка 359](../source/scene/81dbc925cb23f8.html#f56)

Возвращает значение свойства `secondary_positive_limit_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b989ad8c17e0d7"></a>

### `set_secondary_positive_damp_threshold(power: float) → void`

[look_at_modifier_3d.cpp, строка 363](../source/scene/81dbc925cb23f8.html#f57)

Записывает значение свойства `secondary_positive_damp_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-439477ad60345d"></a>

### `get_secondary_positive_damp_threshold() → float`

[look_at_modifier_3d.cpp, строка 367](../source/scene/81dbc925cb23f8.html#f58)

Возвращает значение свойства `secondary_positive_damp_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6cf4e138969390"></a>

### `set_secondary_negative_limit_angle(angle: float) → void`

[look_at_modifier_3d.cpp, строка 371](../source/scene/81dbc925cb23f8.html#f59)

Записывает значение свойства `secondary_negative_limit_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-13bb95bf2aa2da"></a>

### `get_secondary_negative_limit_angle() → float`

[look_at_modifier_3d.cpp, строка 375](../source/scene/81dbc925cb23f8.html#f60)

Возвращает значение свойства `secondary_negative_limit_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-acd5b7278bce45"></a>

### `set_secondary_negative_damp_threshold(power: float) → void`

[look_at_modifier_3d.cpp, строка 379](../source/scene/81dbc925cb23f8.html#f61)

Записывает значение свойства `secondary_negative_damp_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a7d79b6e0a1a41"></a>

### `get_secondary_negative_damp_threshold() → float`

[look_at_modifier_3d.cpp, строка 383](../source/scene/81dbc925cb23f8.html#f62)

Возвращает значение свойства `secondary_negative_damp_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/look_at_modifier_3d.cpp](../source/scene/81dbc925cb23f8.html)
