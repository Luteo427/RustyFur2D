# BoneTwistDisperser3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/BoneTwistDisperser3D.xml)

Узел, который распространяет и распределяет скручивание дочерней кости на родительские кости.

Класс [BoneTwistDisperser3D](type-BoneTwistDisperser3D.md) обеспечивает плавную интерполяцию скручивания между несколькими костями, распределяя скручивание конечной кости по родительским. При этом изменяется только скручивание, без изменения глобальной позиции каждого сустава.
Это полезно для плавного скручивания костей в сочетании с [CopyTransformModifier3D](type-CopyTransformModifier3D.md) и IK.
**Примечание:** Если извлечённое скручивание превышает 180 градусов, происходит переворот. Это поведение аналогично [ConvertTransformModifier3D](type-ConvertTransformModifier3D.md).
**Примечание:** Большинство методов этого класса принимают параметр `index`. Он указывает, какую запись из списка настроек следует возвращать, если IK содержит несколько записей (например, `settings/<index>/root_bone_name`).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-8a549f5b4e9f82"></a>

### `clear_settings() → void`

[bone_twist_disperser_3d.cpp, строка 671](../source/scene/92e323f5e31dc5.html#f49)

Очищает все настройки.

<a id="entry-662d4eec5f7135"></a>

### `get_damping_curve(index: int) → Curve`

[bone_twist_disperser_3d.cpp, строка 451](../source/scene/92e323f5e31dc5.html#f34)

Модификаторы `const`

Возвращает кривую затухания, когда `get_disperse_mode` равен `DISPERSE_MODE_CUSTOM`.

<a id="entry-4ce9a4ccd4455a"></a>

### `get_disperse_mode(index: int) → int`

[bone_twist_disperser_3d.cpp, строка 420](../source/scene/92e323f5e31dc5.html#f30)

Модификаторы `const`

Перечисление результата `BoneTwistDisperser3D.DisperseMode`

Возвращает значение, указывающее, следует ли использовать автоматическое присвоение суммы или разрешить ручное присвоение.

<a id="entry-de2201b941ae2f"></a>

### `get_end_bone(index: int) → int`

[bone_twist_disperser_3d.cpp, строка 319](../source/scene/92e323f5e31dc5.html#f16)

Модификаторы `const`

Возвращает индекс конечной кости цепочки костей.

<a id="entry-d91b58c4a349e7"></a>

### `get_end_bone_direction(index: int) → int`

[bone_twist_disperser_3d.cpp, строка 341](../source/scene/92e323f5e31dc5.html#f20)

Модификаторы `const`

Перечисление результата `SkeletonModifier3D.BoneDirection`

Возвращает направление хвоста конечной кости цепочки костей, когда `is_end_bone_extended` имеет значение `true`.

<a id="entry-1eaaeb910b89d1"></a>

### `get_end_bone_name(index: int) → String`

[bone_twist_disperser_3d.cpp, строка 295](../source/scene/92e323f5e31dc5.html#f14)

Модификаторы `const`

Возвращает имя конечной кости цепочки костей.

<a id="entry-28bfd8ddf42dbf"></a>

### `get_joint_bone(index: int, joint: int) → int`

[bone_twist_disperser_3d.cpp, строка 481](../source/scene/92e323f5e31dc5.html#f37)

Модификаторы `const`

Возвращает индекс кости в `joint` в списке суставов цепочки костей.

<a id="entry-46d6dce4c18db7"></a>

### `get_joint_bone_name(index: int, joint: int) → String`

[bone_twist_disperser_3d.cpp, строка 458](../source/scene/92e323f5e31dc5.html#f35)

Модификаторы `const`

Возвращает имя кости в `joint` в списке суставов цепочки костей.

<a id="entry-eadaa3689c8d15"></a>

### `get_joint_count(index: int) → int`

[bone_twist_disperser_3d.cpp, строка 496](../source/scene/92e323f5e31dc5.html#f39)

Модификаторы `const`

Возвращает количество суставов в списке суставов цепочки костей.

<a id="entry-ea32c78f14b2b1"></a>

### `get_joint_twist_amount(index: int, joint: int) → float`

[bone_twist_disperser_3d.cpp, строка 509](../source/scene/92e323f5e31dc5.html#f41)

Модификаторы `const`

Возвращает величину скручивания в `joint` в списке суставов цепочки костей, когда `get_disperse_mode` имеет значение `DISPERSE_MODE_CUSTOM`.

<a id="entry-7a7d89cedc980b"></a>

### `get_reference_bone(index: int) → int`

[bone_twist_disperser_3d.cpp, строка 409](../source/scene/92e323f5e31dc5.html#f28)

Модификаторы `const`

Возвращает опорную кость для извлечения скручивания в настройке по адресу `index`.
Эта кость является либо концом цепочки, либо ее родительской, в зависимости от `is_end_bone_extended`.

<a id="entry-ebf9aeed0a5ec3"></a>

### `get_reference_bone_name(index: int) → String`

[bone_twist_disperser_3d.cpp, строка 404](../source/scene/92e323f5e31dc5.html#f27)

Модификаторы `const`

Возвращает имя опорной кости для извлечения значения скручивания в настройке по адресу `index`.
Эта кость является либо концом цепочки, либо ее родительской костью, в зависимости от `is_end_bone_extended`.

<a id="entry-88ddd4f1f5d46b"></a>

### `get_root_bone(index: int) → int`

[bone_twist_disperser_3d.cpp, строка 281](../source/scene/92e323f5e31dc5.html#f12)

Модификаторы `const`

Возвращает индекс корневой кости цепочки костей.

<a id="entry-bb1b0cfe3d98e6"></a>

### `get_root_bone_name(index: int) → String`

[bone_twist_disperser_3d.cpp, строка 258](../source/scene/92e323f5e31dc5.html#f10)

Модификаторы `const`

Возвращает имя корневой кости цепочки костей.

<a id="entry-6962b19d185b7c"></a>

### `get_twist_from(index: int) → Quaternion`

[bone_twist_disperser_3d.cpp, строка 362](../source/scene/92e323f5e31dc5.html#f24)

Модификаторы `const`

Возвращает вращение в произвольное состояние перед поворотом для текущей позы кости, чтобы извлечь поворот, когда `is_twist_from_rest` имеет значение `false`.

<a id="entry-4bc0ca61b0640b"></a>

### `get_weight_position(index: int) → float`

[bone_twist_disperser_3d.cpp, строка 430](../source/scene/92e323f5e31dc5.html#f32)

Модификаторы `const`

Возвращает позицию, в которой следует разделить сегмент между суставами для присвоения весов, когда `get_disperse_mode` равен `DISPERSE_MODE_WEIGHTED`.

<a id="entry-cdeef7bd35e323"></a>

### `is_end_bone_extended(index: int) → bool`

[bone_twist_disperser_3d.cpp, строка 331](../source/scene/92e323f5e31dc5.html#f18)

Модификаторы `const`

Возвращает `true`, если конечная кость удлинена и имеет хвост.

<a id="entry-1622f49f21f515"></a>

### `is_twist_from_rest(index: int) → bool`

[bone_twist_disperser_3d.cpp, строка 352](../source/scene/92e323f5e31dc5.html#f22)

Модификаторы `const`

Возвращает `true`, если величина скручивания вычисляется как разница между состоянием покоя кости и текущим положением кости.

<a id="entry-9d41f149a2a495"></a>

### `set_damping_curve(index: int, curve: Curve) → void`

[bone_twist_disperser_3d.cpp, строка 435](../source/scene/92e323f5e31dc5.html#f33)

Устанавливает кривую затухания, когда `get_disperse_mode` имеет значение `DISPERSE_MODE_CUSTOM`.

<a id="entry-a134e046412bd5"></a>

### `set_disperse_mode(index: int, disperse_mode: int) → void`

[bone_twist_disperser_3d.cpp, строка 414](../source/scene/92e323f5e31dc5.html#f29)

Аргумент `disperse_mode` · Перечисление `BoneTwistDisperser3D.DisperseMode`

Определяет, следует ли использовать автоматическое присвоение сумм или разрешить ручное присвоение.

<a id="entry-bb354bdc5cfcbc"></a>

### `set_end_bone(index: int, bone: int) → void`

[bone_twist_disperser_3d.cpp, строка 300](../source/scene/92e323f5e31dc5.html#f15)

Устанавливает индекс конечной кости в костной цепи.

<a id="entry-8597758c03e200"></a>

### `set_end_bone_direction(index: int, bone_direction: int) → void`

[bone_twist_disperser_3d.cpp, строка 336](../source/scene/92e323f5e31dc5.html#f19)

Аргумент `bone_direction` · Перечисление `SkeletonModifier3D.BoneDirection`

Устанавливает направление хвоста конечной кости цепочки костей, когда `is_end_bone_extended` имеет значение `true`.

<a id="entry-89da4252f4d74a"></a>

### `set_end_bone_name(index: int, bone_name: String) → void`

[bone_twist_disperser_3d.cpp, строка 286](../source/scene/92e323f5e31dc5.html#f13)

Задает имя конечной кости цепочки костей.
**Примечание:** Конечная кость должна быть дочерней по отношению к корневой кости.

<a id="entry-282e6844eb0353"></a>

### `set_extend_end_bone(index: int, enabled: bool) → void`

[bone_twist_disperser_3d.cpp, строка 324](../source/scene/92e323f5e31dc5.html#f17)

Если `enabled` равно `true`, конечная кость удлиняется, образуя хвост.
Если `enabled` равно `false`, `get_reference_bone` становится родительским элементом для конечной кости и использует вектор к конечной кости в качестве оси скручивания.

<a id="entry-25be3f4eda597c"></a>

### `set_joint_twist_amount(index: int, joint: int, twist_amount: float) → void`

[bone_twist_disperser_3d.cpp, строка 502](../source/scene/92e323f5e31dc5.html#f40)

Устанавливает величину скручивания в `joint` в списке суставов цепочки костей, когда `get_disperse_mode` имеет значение `DISPERSE_MODE_CUSTOM`.

<a id="entry-4f3dbfab550dad"></a>

### `set_root_bone(index: int, bone: int) → void`

[bone_twist_disperser_3d.cpp, строка 263](../source/scene/92e323f5e31dc5.html#f11)

Устанавливает индекс корневой кости цепочки костей.

<a id="entry-4ab092ffa1545c"></a>

### `set_root_bone_name(index: int, bone_name: String) → void`

[bone_twist_disperser_3d.cpp, строка 249](../source/scene/92e323f5e31dc5.html#f9)

Задает имя корневой кости цепочки костей.

<a id="entry-c50500b137e0da"></a>

### `set_twist_from(index: int, from: Quaternion) → void`

[bone_twist_disperser_3d.cpp, строка 357](../source/scene/92e323f5e31dc5.html#f23)

Устанавливает вращение в произвольное состояние перед скручиванием для текущей позы кости, чтобы извлечь скручивание, когда `is_twist_from_rest` равен `false`.
Другими словами, вызвав `set_twist_from` с помощью `SkeletonModifier3D.modification_processed` конкретного [SkeletonModifier3D](type-SkeletonModifier3D.md), вы можете извлечь только скручивания, сгенерированные модификаторами, обработанными после, но до этого [BoneTwistDisperser3D](type-BoneTwistDisperser3D.md).

<a id="entry-80ad770b121c46"></a>

### `set_twist_from_rest(index: int, enabled: bool) → void`

[bone_twist_disperser_3d.cpp, строка 346](../source/scene/92e323f5e31dc5.html#f21)

Если `enabled` равно `true`, то величина скручивания вычисляется как разница между положением кости в состоянии покоя и текущим положением кости.
Если `enabled` равно `false`, то величина скручивания вычисляется как разница между `get_twist_from` и текущим положением кости. См. также `set_twist_from`.

<a id="entry-80feafc1962654"></a>

### `set_weight_position(index: int, weight_position: float) → void`

[bone_twist_disperser_3d.cpp, строка 425](../source/scene/92e323f5e31dc5.html#f31)

Задает положение, в котором следует разделить сегмент между суставами для присвоения весов, когда `get_disperse_mode` равен `DISPERSE_MODE_WEIGHTED`.
Например, если `weight_position` равен `0.5`, и между тремя суставами существуют два костных сегмента длиной `1.0`, каждому суставу присваиваются веса от корня до конца в соотношениях `0.5`, `1.0` и `0.5`. Тогда значения становятся `0.25`, `0.75` и `1.0` соответственно.

## Свойства

<a id="entry-6b5e771efb7e63"></a>

### `mutable_bone_axes`

Тип `bool` · Запись `set_mutable_bone_axes` · Чтение `are_bone_axes_mutable` · По умолчанию `true`

Если `true`, решатель извлекает ось кости из положения кости каждый кадр.
Если `false`, решатель извлекает ось кости из положения кости и кэширует её.

<a id="entry-f5c856618210e4"></a>

### `setting_count`

Тип `int` · Запись `set_setting_count` · Чтение `get_setting_count` · По умолчанию `0`

Количество настроек.

## Константы и перечисления

<a id="entry-c7e66dfdf07b1d"></a>

### `DISPERSE_MODE_EVEN`

Значение `0` · Перечисление `DisperseMode`

Назначьте значения таким образом, чтобы они монотонно возрастали от `0.0` до `1.0`, обеспечивая при этом равенство всех весов. Например, для пяти суставов значения будут `0.2`, `0.4`, `0.6`, `0.8` и `1.0`, начиная с корневой кости.

<a id="entry-0f3feb09082050"></a>

### `DISPERSE_MODE_WEIGHTED`

Значение `1` · Перечисление `DisperseMode`

Назначьте значения таким образом, чтобы они монотонно возрастали от `0.0` до `1.0` в зависимости от длины костей между суставными сегментами. См. также `set_weight_position`.

<a id="entry-a05744f28deb28"></a>

### `DISPERSE_MODE_CUSTOM`

Значение `2` · Перечисление `DisperseMode`

Вы можете присваивать произвольные значения списку суставов. См. также `set_joint_twist_amount`.
Когда `is_end_bone_extended` имеет значение `false`, дочерний элемент опорной кости существует исключительно для определения оси скручивания, поэтому его пользовательское значение абсолютно никак не влияет на результат.

## Дополнительные методы в дампе Windows

<a id="entry-e1f94580807e01"></a>

### `set_setting_count(count: int) → void`

[bone_twist_disperser_3d.cpp, строка 652](../source/scene/92e323f5e31dc5.html#f48)

Записывает значение свойства `setting_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d03b955d3a272f"></a>

### `get_setting_count() → int`

[bone_twist_disperser_3d.cpp, строка 648](../source/scene/92e323f5e31dc5.html#f47)

Возвращает значение свойства `setting_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-33bf601690450d"></a>

### `set_mutable_bone_axes(enabled: bool) → void`

[bone_twist_disperser_3d.cpp, строка 241](../source/scene/92e323f5e31dc5.html#f7)

Записывает значение свойства `mutable_bone_axes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c17447cbfa7c80"></a>

### `are_bone_axes_mutable() → bool`

[bone_twist_disperser_3d.cpp, строка 245](../source/scene/92e323f5e31dc5.html#f8)

Возвращает значение свойства `mutable_bone_axes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/bone_twist_disperser_3d.cpp](../source/scene/92e323f5e31dc5.html)
