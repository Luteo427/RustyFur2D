# AimModifier3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [BoneConstraint3D](type-BoneConstraint3D.md) → [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AimModifier3D.xml)

[AimModifier3D](type-AimModifier3D.md) вращает кость, чтобы она смотрела на опорную кость.

Это упрощённая версия [LookAtModifier3D](type-LookAtModifier3D.md), которая допускает только кость к референсу без дополнительных настроек, таких как ограничение угла или заданной по времени интерполяции.
Эта функция упрощена, но взамен она имплементирована с сглаженным трекингом без euler, смотреть `set_use_euler`.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-dac484d77b3d6f"></a>

### `get_forward_axis(index: int) → int`

[aim_modifier_3d.cpp, строка 123](../source/scene/fb2d07fd1dd8a6.html#f6)

Модификаторы `const`

Перечисление результата `SkeletonModifier3D.BoneAxis`

Возвращает переднюю ось кости.

<a id="entry-faa36c31e7ff8b"></a>

### `get_primary_rotation_axis(index: int) → int`

[aim_modifier_3d.cpp, строка 150](../source/scene/fb2d07fd1dd8a6.html#f10)

Модификаторы `const`

Перечисление результата `Vector3.Axis`

Возвращает ось первого вращения. Включено только если `is_using_euler` равен `true`.

<a id="entry-c04c9a80c575ae"></a>

### `is_relative(index: int) → bool`

[aim_modifier_3d.cpp, строка 174](../source/scene/fb2d07fd1dd8a6.html#f14)

Модификаторы `const`

Возвращает `true`, если относительная опция включена в настройке в `index`.

<a id="entry-77223d226f90f4"></a>

### `is_using_euler(index: int) → bool`

[aim_modifier_3d.cpp, строка 137](../source/scene/fb2d07fd1dd8a6.html#f8)

Модификаторы `const`

Возвращает `true`, если обеспечивает вращение с использованием Эйлера.

<a id="entry-7708f40bc1814b"></a>

### `is_using_secondary_rotation(index: int) → bool`

[aim_modifier_3d.cpp, строка 162](../source/scene/fb2d07fd1dd8a6.html#f12)

Модификаторы `const`

Возвращает `true`, если обеспечивает вращение по двум осям. Это работает только если `is_using_euler` равен `true`.

<a id="entry-4dbb4105b04d6d"></a>

### `set_forward_axis(index: int, axis: int) → void`

[aim_modifier_3d.cpp, строка 116](../source/scene/fb2d07fd1dd8a6.html#f5)

Аргумент `axis` · Перечисление `SkeletonModifier3D.BoneAxis`

Устанавливает переднюю ось кости.

<a id="entry-c5a6965ea2e2be"></a>

### `set_primary_rotation_axis(index: int, axis: int) → void`

[aim_modifier_3d.cpp, строка 143](../source/scene/fb2d07fd1dd8a6.html#f9)

Аргумент `axis` · Перечисление `Vector3.Axis`

Устанавливает ось первого вращения. Работает только если `is_using_euler` равен `true`.

<a id="entry-5245f7a7d9fecf"></a>

### `set_relative(index: int, enabled: bool) → void`

[aim_modifier_3d.cpp, строка 168](../source/scene/fb2d07fd1dd8a6.html#f13)

Устанавливает параметр relative в настройках по адресу `index` в значение `enabled`.
Если параметр `enabled` установлен в значение `true`, вращение применяется относительно текущей позы.
Если параметр `enabled` установлен в значение `false`, вращение применяется относительно остальных параметров. Это означает замену текущей позы результатом [AimModifier3D](type-AimModifier3D.md).

<a id="entry-c3da8f32b20a77"></a>

### `set_use_euler(index: int, enabled: bool) → void`

[aim_modifier_3d.cpp, строка 129](../source/scene/fb2d07fd1dd8a6.html#f7)

Если задан `enabled` к `true`, то предоставляется вращение без использования euler.
Если задан `enabled` к `false`, то предоставляется вращение с использованием пути, заданного передним осевым вектором и вектором, направленным к референсу.

<a id="entry-606bd61a8ab162"></a>

### `set_use_secondary_rotation(index: int, enabled: bool) → void`

[aim_modifier_3d.cpp, строка 156](../source/scene/fb2d07fd1dd8a6.html#f11)

Если задан `enabled` к `true`, то предоставляется вращение по двум осям. Включено только если `is_using_euler` задан `true`.

## Свойства

<a id="entry-f5c856618210e4"></a>

### `setting_count`

Тип `int` · Запись `set_setting_count` · Чтение `get_setting_count` · По умолчанию `0`

Количество настроек в модификаторе.

## Реализация в исходниках

- [scene/3d/aim_modifier_3d.cpp](../source/scene/fb2d07fd1dd8a6.html)
