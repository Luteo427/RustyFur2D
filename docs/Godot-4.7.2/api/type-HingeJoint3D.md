# HingeJoint3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Joint3D](type-Joint3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/HingeJoint3D.xml)

Физический сустав, ограничивающий вращение трехмерного физического тела вокруг оси относительно другого физического тела.

Физический сустав, который ограничивает вращение трехмерного физического тела вокруг оси относительно другого физического тела. Например, Тело A может быть [StaticBody3D](type-StaticBody3D.md), представляющим дверную петлю, вокруг которой вращается [RigidBody3D](type-RigidBody3D.md).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-e31d9f239a76c9"></a>

### `get_flag(flag: int) → bool`

[hinge_joint_3d.cpp, строка 95](../source/scene/7e4d1ea0676ec1.html#f4)

Модификаторы `const`

Аргумент `flag` · Перечисление `HingeJoint3D.Flag`

Возвращает значение указанного флага.

<a id="entry-b83b159f2414cd"></a>

### `get_param(param: int) → float`

[hinge_joint_3d.cpp, строка 80](../source/scene/7e4d1ea0676ec1.html#f2)

Модификаторы `const`

Аргумент `param` · Перечисление `HingeJoint3D.Param`

Возвращает значение указанного параметра.

<a id="entry-1fa1e51b281e70"></a>

### `set_flag(flag: int, enabled: bool) → void`

[hinge_joint_3d.cpp, строка 85](../source/scene/7e4d1ea0676ec1.html#f3)

Аргумент `flag` · Перечисление `HingeJoint3D.Flag`

Если `true`, включает указанный флаг.

<a id="entry-051ccf67684513"></a>

### `set_param(param: int, value: float) → void`

[hinge_joint_3d.cpp, строка 70](../source/scene/7e4d1ea0676ec1.html#f1)

Аргумент `param` · Перечисление `HingeJoint3D.Param`

Устанавливает значение указанного параметра.

## Свойства

<a id="entry-85c4307404d44b"></a>

### `angular_limit/bias`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.3`

Скорость, с которой корректируется вращение по оси, перпендикулярной шарниру.

<a id="entry-db23cd91c029f9"></a>

### `angular_limit/enable`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · По умолчанию `false`

Если `true`, то максимальный и минимальный поворот шарниров, определяемый `angular_limit/lower` и `angular_limit/upper`, имеет значение.

<a id="entry-929c4e1e25c899"></a>

### `angular_limit/lower`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `-1.5707964`

Минимальное вращение. Активно только если `angular_limit/enable` равен `true`.

<a id="entry-14c3fffab91914"></a>

### `angular_limit/relaxation`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Чем ниже это значение, тем сильнее замедляется вращение.

<a id="entry-61e3176f2882ae"></a>

### `angular_limit/softness`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.9`

Коэффициент мягкости углового ограничения шарнира. Действие параметра зависит от используемого физического бэкенда.

**deprecated** Это свойство никогда не устанавливается движком и сохраняется в целях совместимости.

<a id="entry-82868263f15db8"></a>

### `angular_limit/upper`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.5707964`

Максимальное вращение. Активно только если `angular_limit/enable` равен `true`.

<a id="entry-5b5077869cbd9d"></a>

### `motor/enable`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · По умолчанию `false`

При активации двигатель поворачивает шарнир.

<a id="entry-b801ae3faadb4b"></a>

### `motor/max_impulse`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Максимальное ускорение двигателя.

<a id="entry-28deb27b7fc00d"></a>

### `motor/target_velocity`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Целевая скорость двигателя.

<a id="entry-acfab40139d41d"></a>

### `params/bias`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.3`

Скорость, с которой два тела притягиваются друг к другу, когда они движутся в разных направлениях.

## Константы и перечисления

<a id="entry-083b52fd587f0d"></a>

### `PARAM_BIAS`

Значение `0` · Перечисление `Param`

Скорость, с которой два тела притягиваются друг к другу, когда они движутся в разных направлениях.

<a id="entry-9ba26d1caf228d"></a>

### `PARAM_LIMIT_UPPER`

Значение `1` · Перечисление `Param`

Максимальное вращение. Активно только если `angular_limit/enable` равен `true`.

<a id="entry-34188ba1669457"></a>

### `PARAM_LIMIT_LOWER`

Значение `2` · Перечисление `Param`

Минимальное вращение. Активно только если `angular_limit/enable` равен `true`.

<a id="entry-9c837f63e49234"></a>

### `PARAM_LIMIT_BIAS`

Значение `3` · Перечисление `Param`

Скорость, с которой корректируется вращение по оси, перпендикулярной шарниру.

<a id="entry-0bf1f583dc847c"></a>

### `PARAM_LIMIT_SOFTNESS`

Значение `4` · Перечисление `Param`

**deprecated** Это свойство никогда не используется движком и сохраняется в целях совместимости.

<a id="entry-331ed14a277d0d"></a>

### `PARAM_LIMIT_RELAXATION`

Значение `5` · Перечисление `Param`

Чем ниже это значение, тем сильнее замедляется вращение.

<a id="entry-2a9affb0e9c4b5"></a>

### `PARAM_MOTOR_TARGET_VELOCITY`

Значение `6` · Перечисление `Param`

Целевая скорость двигателя.

<a id="entry-4d574e756308e2"></a>

### `PARAM_MOTOR_MAX_IMPULSE`

Значение `7` · Перечисление `Param`

Максимальное ускорение двигателя.

<a id="entry-ce22d4a8c6f733"></a>

### `PARAM_MAX`

Значение `8` · Перечисление `Param`

Представляет размер перечисления `Param`.

<a id="entry-9a9fd88b6454cd"></a>

### `FLAG_USE_LIMIT`

Значение `0` · Перечисление `Flag`

Если `true`, то максимальный и минимальный поворот шарниров, определяемый `angular_limit/lower` и `angular_limit/upper`, имеет значение.

<a id="entry-3641e20e9c5cc2"></a>

### `FLAG_ENABLE_MOTOR`

Значение `1` · Перечисление `Flag`

При активации двигатель поворачивает шарнир.

<a id="entry-cb1d698966d0d3"></a>

### `FLAG_MAX`

Значение `2` · Перечисление `Flag`

Представляет размер перечисления `Flag`.

## Реализация в исходниках

- [scene/3d/physics/joints/hinge_joint_3d.cpp](../source/scene/7e4d1ea0676ec1.html)
