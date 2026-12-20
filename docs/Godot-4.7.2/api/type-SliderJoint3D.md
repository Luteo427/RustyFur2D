# SliderJoint3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Joint3D](type-Joint3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SliderJoint3D.xml)

Физический сустав, ограничивающий движение трехмерного физического тела вдоль оси относительно другого физического тела.

Физический сустав, ограничивающий движение трехмерного физического тела вдоль оси относительно другого физического тела. Например, тело A может быть [StaticBody3D](type-StaticBody3D.md), представляющим основание поршня, в то время как тело B может быть [RigidBody3D](type-RigidBody3D.md), представляющим головку поршня, движущуюся вверх и вниз.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-b83b159f2414cd"></a>

### `get_param(param: int) → float`

[slider_joint_3d.cpp, строка 99](../source/scene/960e66e543018c.html#f2)

Модификаторы `const`

Аргумент `param` · Перечисление `SliderJoint3D.Param`

Возвращает значение указанного параметра.

<a id="entry-051ccf67684513"></a>

### `set_param(param: int, value: float) → void`

[slider_joint_3d.cpp, строка 90](../source/scene/960e66e543018c.html#f1)

Аргумент `param` · Перечисление `SliderJoint3D.Param`

Присваивает `value` указанному параметру.

## Свойства

<a id="entry-ab9ad392b0733a"></a>

### `angular_limit/damping`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.0`

Величина затухания вращения при превышении предела.
Более низкое значение затухания позволяет вращению, инициированному телом A, медленнее распространяться на тело B.

<a id="entry-92b1c6e9434545"></a>

### `angular_limit/lower_angle`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.0`

Нижний предел поворота ползунка.

<a id="entry-aee0cf408aa0f8"></a>

### `angular_limit/restitution`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.7`

Величина восстановления вращения при превышении предела.
Не влияет на затухание.

<a id="entry-61e3176f2882ae"></a>

### `angular_limit/softness`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Коэффициент, применяемый ко всему вращению после превышения предела.
Делает все вращение медленнее, если находится в диапазоне от 0 до 1.

<a id="entry-c02d61f199d959"></a>

### `angular_limit/upper_angle`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.0`

Верхний предел поворота ползунка.

<a id="entry-e02cb75864de20"></a>

### `angular_motion/damping`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Величина затухания вращения в пределах.

<a id="entry-5d96f0b59863fe"></a>

### `angular_motion/restitution`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.7`

Сумма возмещения ротации в пределах.

<a id="entry-accfb2a1b4c4d8"></a>

### `angular_motion/softness`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Фактор, применяемый ко всем вращениям в пределах лимитов.

<a id="entry-b6858184fe557b"></a>

### `angular_ortho/damping`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Величина демпфирования вращения по осям, ортогональным ползунку.

<a id="entry-4061e688a5aa43"></a>

### `angular_ortho/restitution`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.7`

Величина восстановления вращения по осям, ортогональным ползунку.

<a id="entry-4275c4f6c189f3"></a>

### `angular_ortho/softness`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Фактор, применяемый ко всем вращениям вдоль осей, ортогональных слайдеру.

<a id="entry-0dcb89acbc3931"></a>

### `linear_limit/damping`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Количество затухания, которое происходит после превышения предела, определенного `linear_limit/lower_distance` и `linear_limit/upper_distance`.

<a id="entry-1763be25afcef2"></a>

### `linear_limit/lower_distance`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `-1.0`

Минимальная разница между точками поворота по оси X до наступления амортизации.

<a id="entry-5652b882ec9cfa"></a>

### `linear_limit/restitution`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.7`

Величина возмещения после превышения пределов. Чем ниже, тем больше теряется энергия скорости.

<a id="entry-9d5f67f6e059a3"></a>

### `linear_limit/softness`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Фактор, применяемый к движению по оси ползунка после превышения пределов. Чем ниже, тем медленнее движение.

<a id="entry-82be98d2469624"></a>

### `linear_limit/upper_distance`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Максимальная разница между точками поворота по оси X до наступления амортизации.

<a id="entry-bf68467443fa56"></a>

### `linear_motion/damping`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.0`

Величина демпфирования внутри пределов ползунка.

<a id="entry-fa5912cd5d24c7"></a>

### `linear_motion/restitution`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.7`

Сумма возмещения в пределах ползунка.

<a id="entry-5863794648f236"></a>

### `linear_motion/softness`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Фактор, применяемый к движению по оси ползунка, пока ползунок находится в пределах. Чем ниже, тем медленнее движение.

<a id="entry-f40436f3df1ed0"></a>

### `linear_ortho/damping`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Величина демпфирования при движении по осям, перпендикулярным ползунку.

<a id="entry-5375f721c11bf4"></a>

### `linear_ortho/restitution`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.7`

Величина восстановления при движении по осям, ортогональным ползунку.

<a id="entry-3857176ae201db"></a>

### `linear_ortho/softness`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Коэффициент, применяемый к движению по осям, ортогональным ползунку.

## Константы и перечисления

<a id="entry-9bffadaaa6e219"></a>

### `PARAM_LINEAR_LIMIT_UPPER`

Значение `0` · Перечисление `Param`

Константа для доступа к `linear_limit/upper_distance`. Максимальная разница между точками поворота на их оси X до того, как произойдет амортизация.

<a id="entry-488039ebed9cf7"></a>

### `PARAM_LINEAR_LIMIT_LOWER`

Значение `1` · Перечисление `Param`

Константа для доступа к `linear_limit/lower_distance`. Минимальная разница между точками поворота на их оси X до того, как произойдет амортизация.

<a id="entry-5c7d76c91ad833"></a>

### `PARAM_LINEAR_LIMIT_SOFTNESS`

Значение `2` · Перечисление `Param`

Константа для доступа к `linear_limit/softness`. Фактор, применяемый к движению по оси ползунка после превышения пределов. Чем ниже, тем медленнее движение.

<a id="entry-9b2d02721f4273"></a>

### `PARAM_LINEAR_LIMIT_RESTITUTION`

Значение `3` · Перечисление `Param`

Константа для доступа к `linear_limit/restitution`. Величина восстановления после превышения пределов. Чем ниже, тем больше теряется энергия скорости.

<a id="entry-30ff7ac445c22a"></a>

### `PARAM_LINEAR_LIMIT_DAMPING`

Значение `4` · Перечисление `Param`

Константа для доступа к `linear_limit/damping`. Величина затухания после превышения пределов ползунка.

<a id="entry-e1ecc4d6a8b455"></a>

### `PARAM_LINEAR_MOTION_SOFTNESS`

Значение `5` · Перечисление `Param`

Константа для доступа к `linear_motion/softness`. Фактор, применяемый к движению по оси ползунка, пока ползунок находится в пределах. Чем ниже, тем медленнее движение.

<a id="entry-0bd114e6174453"></a>

### `PARAM_LINEAR_MOTION_RESTITUTION`

Значение `6` · Перечисление `Param`

Константа для доступа к `linear_motion/restitution`. Величина восстановления в пределах ползунка.

<a id="entry-93f68632feac79"></a>

### `PARAM_LINEAR_MOTION_DAMPING`

Значение `7` · Перечисление `Param`

Константа для доступа к `linear_motion/damping`. Величина демпфирования внутри пределов ползунка.

<a id="entry-376e226ff55592"></a>

### `PARAM_LINEAR_ORTHOGONAL_SOFTNESS`

Значение `8` · Перечисление `Param`

Константа для доступа к `linear_ortho/softness`. Коэффициент, применяемый к движению по осям, перпендикулярным ползунку.

<a id="entry-f2739a8281fb40"></a>

### `PARAM_LINEAR_ORTHOGONAL_RESTITUTION`

Значение `9` · Перечисление `Param`

Константа для доступа к `linear_motion/restitution`. Величина восстановления, когда движение происходит по осям, перпендикулярным ползунку.

<a id="entry-970886826d7bb6"></a>

### `PARAM_LINEAR_ORTHOGONAL_DAMPING`

Значение `10` · Перечисление `Param`

Константа для доступа к `linear_motion/damping`. Величина демпфирования при движении по осям, перпендикулярным ползунку.

<a id="entry-71fd8c709f2a15"></a>

### `PARAM_ANGULAR_LIMIT_UPPER`

Значение `11` · Перечисление `Param`

Константа для доступа к `angular_limit/upper_angle`. Верхний предел поворота в ползунке.

<a id="entry-dc8ed476eda647"></a>

### `PARAM_ANGULAR_LIMIT_LOWER`

Значение `12` · Перечисление `Param`

Константа для доступа к `angular_limit/lower_angle`. Нижний предел поворота в ползунке.

<a id="entry-12fc966994b19f"></a>

### `PARAM_ANGULAR_LIMIT_SOFTNESS`

Значение `13` · Перечисление `Param`

Константа для доступа к `angular_limit/softness`. Фактор, применяемый ко всем вращениям после превышения предела.

<a id="entry-f881e2498daa4f"></a>

### `PARAM_ANGULAR_LIMIT_RESTITUTION`

Значение `14` · Перечисление `Param`

Константа для доступа к `angular_limit/restitution`. Величина восстановления вращения при превышении предела.

<a id="entry-e45957f0f2b59b"></a>

### `PARAM_ANGULAR_LIMIT_DAMPING`

Значение `15` · Перечисление `Param`

Константа для доступа к `angular_limit/damping`. Величина амортизации вращения при превышении предела.

<a id="entry-db955dbe4b04a2"></a>

### `PARAM_ANGULAR_MOTION_SOFTNESS`

Значение `16` · Перечисление `Param`

Константа для доступа к `angular_motion/softness`. Фактор, применяемый ко всем вращениям в пределах.

<a id="entry-f43518e63f933f"></a>

### `PARAM_ANGULAR_MOTION_RESTITUTION`

Значение `17` · Перечисление `Param`

Константа для доступа к `angular_motion/restitution`. Величина восстановления вращения в пределах.

<a id="entry-55cd5b42f2a7ac"></a>

### `PARAM_ANGULAR_MOTION_DAMPING`

Значение `18` · Перечисление `Param`

Константа для доступа к `angular_motion/damping`. Величина амортизации вращения в пределах.

<a id="entry-d2de6e516f261f"></a>

### `PARAM_ANGULAR_ORTHOGONAL_SOFTNESS`

Значение `19` · Перечисление `Param`

Константа для доступа к `angular_ortho/softness`. Коэффициент, применяемый ко всем вращениям по осям, перпендикулярным ползунку.

<a id="entry-8b105bf53616dc"></a>

### `PARAM_ANGULAR_ORTHOGONAL_RESTITUTION`

Значение `20` · Перечисление `Param`

Константа для доступа к `angular_ortho/restitution`. Величина восстановления вращения по осям, перпендикулярным ползунку.

<a id="entry-d32b099efcc5b4"></a>

### `PARAM_ANGULAR_ORTHOGONAL_DAMPING`

Значение `21` · Перечисление `Param`

Константа для доступа к `angular_ortho/damping`. Величина демпфирования вращения по осям, перпендикулярным ползунку.

<a id="entry-ce22d4a8c6f733"></a>

### `PARAM_MAX`

Значение `22` · Перечисление `Param`

Представляет размер перечисления `Param`.

## Реализация в исходниках

- [scene/3d/physics/joints/slider_joint_3d.cpp](../source/scene/960e66e543018c.html)
