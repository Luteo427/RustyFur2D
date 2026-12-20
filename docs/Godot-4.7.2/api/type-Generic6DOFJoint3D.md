# Generic6DOFJoint3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Joint3D](type-Joint3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Generic6DOFJoint3D.xml)

Физический сустав, обеспечивающий сложные движения и вращения между двумя трехмерными физическими телами.

[Generic6DOFJoint3D](type-Generic6DOFJoint3D.md) (6 степеней свободы) соединение позволяет реализовывать пользовательские типы соединений, блокируя вращение и перемещение определенных осей.
Первые 3 степени свободы представляют линейное движение физических тел, а последние 3 степени свободы представляют угловое движение физических тел. Каждая ось может быть либо заблокирована, либо ограничена.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-c6d2d2ae958fe8"></a>

### `get_flag_x(flag: int) → bool`

[generic_6dof_joint_3d.cpp, строка 253](../source/scene/56229fa6d14524.html#f8)

Модификаторы `const`

Аргумент `flag` · Перечисление `Generic6DOFJoint3D.Flag`

Читает флаг ограничения по локальной оси X. Конкретное ограничение определяет переданное значение перечисления.

<a id="entry-c70606aeda114f"></a>

### `get_flag_y(flag: int) → bool`

[generic_6dof_joint_3d.cpp, строка 267](../source/scene/56229fa6d14524.html#f10)

Модификаторы `const`

Аргумент `flag` · Перечисление `Generic6DOFJoint3D.Flag`

Читает флаг ограничения по локальной оси Y. Конкретное ограничение определяет переданное значение перечисления.

<a id="entry-a37ba1723eaf84"></a>

### `get_flag_z(flag: int) → bool`

[generic_6dof_joint_3d.cpp, строка 281](../source/scene/56229fa6d14524.html#f12)

Модификаторы `const`

Аргумент `flag` · Перечисление `Generic6DOFJoint3D.Flag`

Читает флаг ограничения по локальной оси Z. Конкретное ограничение определяет переданное значение перечисления.

<a id="entry-09caf7373139a2"></a>

### `get_param_x(param: int) → float`

[generic_6dof_joint_3d.cpp, строка 211](../source/scene/56229fa6d14524.html#f2)

Модификаторы `const`

Аргумент `param` · Перечисление `Generic6DOFJoint3D.Param`

Читает параметр ограничения по локальной оси X. Конкретное ограничение определяет переданное значение перечисления.

<a id="entry-e62c9045254c25"></a>

### `get_param_y(param: int) → float`

[generic_6dof_joint_3d.cpp, строка 225](../source/scene/56229fa6d14524.html#f4)

Модификаторы `const`

Аргумент `param` · Перечисление `Generic6DOFJoint3D.Param`

Читает параметр ограничения по локальной оси Y. Конкретное ограничение определяет переданное значение перечисления.

<a id="entry-c64f742dcb8711"></a>

### `get_param_z(param: int) → float`

[generic_6dof_joint_3d.cpp, строка 239](../source/scene/56229fa6d14524.html#f6)

Модификаторы `const`

Аргумент `param` · Перечисление `Generic6DOFJoint3D.Param`

Читает параметр ограничения по локальной оси Z. Конкретное ограничение определяет переданное значение перечисления.

<a id="entry-abc935d7ce70da"></a>

### `set_flag_x(flag: int, value: bool) → void`

[generic_6dof_joint_3d.cpp, строка 244](../source/scene/56229fa6d14524.html#f7)

Аргумент `flag` · Перечисление `Generic6DOFJoint3D.Flag`

Устанавливает флаг ограничения по локальной оси X. Конкретное ограничение определяет переданное значение перечисления.

<a id="entry-2d896495652537"></a>

### `set_flag_y(flag: int, value: bool) → void`

[generic_6dof_joint_3d.cpp, строка 258](../source/scene/56229fa6d14524.html#f9)

Аргумент `flag` · Перечисление `Generic6DOFJoint3D.Flag`

Устанавливает флаг ограничения по локальной оси Y. Конкретное ограничение определяет переданное значение перечисления.

<a id="entry-ff1453e29b530d"></a>

### `set_flag_z(flag: int, value: bool) → void`

[generic_6dof_joint_3d.cpp, строка 272](../source/scene/56229fa6d14524.html#f11)

Аргумент `flag` · Перечисление `Generic6DOFJoint3D.Flag`

Устанавливает флаг ограничения по локальной оси Z. Конкретное ограничение определяет переданное значение перечисления.

<a id="entry-034f73c5f2fcfe"></a>

### `set_param_x(param: int, value: float) → void`

[generic_6dof_joint_3d.cpp, строка 201](../source/scene/56229fa6d14524.html#f1)

Аргумент `param` · Перечисление `Generic6DOFJoint3D.Param`

Устанавливает параметр ограничения по локальной оси X. Конкретное ограничение определяет переданное значение перечисления.

<a id="entry-5f8c4f3e9e9bd0"></a>

### `set_param_y(param: int, value: float) → void`

[generic_6dof_joint_3d.cpp, строка 216](../source/scene/56229fa6d14524.html#f3)

Аргумент `param` · Перечисление `Generic6DOFJoint3D.Param`

Устанавливает параметр ограничения по локальной оси Y. Конкретное ограничение определяет переданное значение перечисления.

<a id="entry-bc586ed2bff26a"></a>

### `set_param_z(param: int, value: float) → void`

[generic_6dof_joint_3d.cpp, строка 230](../source/scene/56229fa6d14524.html#f5)

Аргумент `param` · Перечисление `Generic6DOFJoint3D.Param`

Устанавливает параметр ограничения по локальной оси Z. Конкретное ограничение определяет переданное значение перечисления.

## Свойства

<a id="entry-a03bee35c42455"></a>

### `angular_limit_x/damping`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `1.0`

Величина вращательного демпфирования по оси X. 
Чем ниже, тем больше времени требуется импульсу с одной стороны, чтобы переместиться на другую сторону.

<a id="entry-5c7aa3988189b4"></a>

### `angular_limit_x/enabled`

Тип `bool` · Запись `set_flag_x` · Чтение `get_flag_x` · По умолчанию `true`

Если `true`, вращение по оси X ограничено.

<a id="entry-98e997f371af10"></a>

### `angular_limit_x/erp`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.5`

При вращении по оси X этот коэффициент допуска погрешности определяет, насколько замедляется коррекция. Чем ниже, тем медленнее.

<a id="entry-315212110e6a4c"></a>

### `angular_limit_x/force_limit`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.0`

Максимальное значение силы, которое может возникнуть при вращении вокруг оси X.

<a id="entry-6d1ff5580329bf"></a>

### `angular_limit_x/lower_angle`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.0`

Минимальное вращение в отрицательном направлении для освобождения и вращения вокруг оси X.

<a id="entry-cf98ae743d09fa"></a>

### `angular_limit_x/restitution`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.0`

Величина вращательного восстановления по оси X. Чем меньше, тем больше происходит восстановление.

<a id="entry-fee9505263a0a1"></a>

### `angular_limit_x/softness`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.5`

Скорость всех вращений по оси X.

<a id="entry-02179d4df2caec"></a>

### `angular_limit_x/upper_angle`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.0`

Минимальное вращение в положительном направлении для отрыва и вращения вокруг оси X.

<a id="entry-35c9ada4ce1e75"></a>

### `angular_limit_y/damping`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `1.0`

Величина вращательного демпфирования по оси Y. Чем ниже, тем больше демпфирование.

<a id="entry-bcb6588b981304"></a>

### `angular_limit_y/enabled`

Тип `bool` · Запись `set_flag_y` · Чтение `get_flag_y` · По умолчанию `true`

Если `true`, вращение по оси Y ограничено.

<a id="entry-7a54aee61de0df"></a>

### `angular_limit_y/erp`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.5`

При вращении по оси Y этот коэффициент допуска погрешности определяет, насколько замедляется коррекция. Чем ниже, тем медленнее.

<a id="entry-75e0645700b9e7"></a>

### `angular_limit_y/force_limit`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.0`

Максимальное значение силы, которое может возникнуть при вращении вокруг оси Y.

<a id="entry-b0833be1cd8139"></a>

### `angular_limit_y/lower_angle`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.0`

Максимальное значение силы, которое может возникнуть при вращении вокруг оси Y.

<a id="entry-841e7a5980e289"></a>

### `angular_limit_y/restitution`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.0`

Величина вращательного восстановления по оси Y. Чем ниже, тем больше происходит восстановление.

<a id="entry-da1206a9bd5f7a"></a>

### `angular_limit_y/softness`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.5`

Скорость всех вращений по оси Y.

<a id="entry-2d5c87a8cc1c67"></a>

### `angular_limit_y/upper_angle`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.0`

Минимальное вращение в положительном направлении для освобождения и вращения вокруг оси Y.

<a id="entry-ac4292f8e72d8e"></a>

### `angular_limit_z/damping`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `1.0`

Величина вращательного демпфирования по оси Z. Чем ниже, тем больше демпфирование.

<a id="entry-790bb48b36521b"></a>

### `angular_limit_z/enabled`

Тип `bool` · Запись `set_flag_z` · Чтение `get_flag_z` · По умолчанию `true`

Если `true`, вращение по оси Z ограничено.

<a id="entry-7b30685556077a"></a>

### `angular_limit_z/erp`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.5`

При вращении по оси Z этот коэффициент допуска погрешности определяет, насколько замедляется коррекция. Чем ниже, тем медленнее.

<a id="entry-949ac6b3902b5b"></a>

### `angular_limit_z/force_limit`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.0`

Максимальное значение силы, которое может возникнуть при вращении вокруг оси Z.

<a id="entry-3b541106d15f8e"></a>

### `angular_limit_z/lower_angle`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.0`

Минимальное вращение в отрицательном направлении для отрыва и вращения вокруг оси Z.

<a id="entry-a33102b5218e5a"></a>

### `angular_limit_z/restitution`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.0`

Величина вращательного восстановления по оси Z. Чем меньше, тем больше происходит восстановление.

<a id="entry-c25728aa4012bd"></a>

### `angular_limit_z/softness`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.5`

Скорость всех вращений по оси Z.

<a id="entry-f0ddd8987da032"></a>

### `angular_limit_z/upper_angle`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.0`

Минимальное вращение в положительном направлении для отрыва и вращения вокруг оси Z.

<a id="entry-351d73f9a2f3ec"></a>

### `angular_motor_x/enabled`

Тип `bool` · Запись `set_flag_x` · Чтение `get_flag_x` · По умолчанию `false`

Если `true`, вращающийся двигатель по оси X включен.

<a id="entry-3f8762071632d0"></a>

### `angular_motor_x/force_limit`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `300.0`

Максимальное ускорение двигателя по оси X.

<a id="entry-0c8822704a80a9"></a>

### `angular_motor_x/target_velocity`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.0`

Целевая скорость двигателя по оси X.

<a id="entry-ca142c70bb4bf6"></a>

### `angular_motor_y/enabled`

Тип `bool` · Запись `set_flag_y` · Чтение `get_flag_y` · По умолчанию `false`

Если `true`, вращающийся двигатель по оси Y включен.

<a id="entry-d4e696aaf6dac6"></a>

### `angular_motor_y/force_limit`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `300.0`

Максимальное ускорение двигателя по оси Y.

<a id="entry-0ca25f43f31e73"></a>

### `angular_motor_y/target_velocity`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.0`

Целевая скорость двигателя по оси Y.

<a id="entry-48a0fe8ae57568"></a>

### `angular_motor_z/enabled`

Тип `bool` · Запись `set_flag_z` · Чтение `get_flag_z` · По умолчанию `false`

Если `true`, вращающийся двигатель по оси Z включен.

<a id="entry-cb0da88fbb32cd"></a>

### `angular_motor_z/force_limit`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `300.0`

Максимальное ускорение двигателя по оси Z.

<a id="entry-bc935d823f3c68"></a>

### `angular_motor_z/target_velocity`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.0`

Целевая скорость двигателя по оси Z.

<a id="entry-f36e5898f13cf5"></a>

### `angular_spring_x/damping`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.0`

Задаёт коэффициент затухания угловой пружины по локальной оси X.

<a id="entry-2c842a78805d58"></a>

### `angular_spring_x/enabled`

Тип `bool` · Запись `set_flag_x` · Чтение `get_flag_x` · По умолчанию `false`

Включает действие угловой пружины по локальной оси X.

<a id="entry-594f38c7fb47ee"></a>

### `angular_spring_x/equilibrium_point`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.0`

Задаёт положение равновесия угловой пружины по локальной оси X.

<a id="entry-2455d474d32a3d"></a>

### `angular_spring_x/stiffness`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.0`

Задаёт жёсткость угловой пружины по локальной оси X.

<a id="entry-eefa0ad2bc1bb4"></a>

### `angular_spring_y/damping`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.0`

Задаёт коэффициент затухания угловой пружины по локальной оси Y.

<a id="entry-99f724f9fdcf31"></a>

### `angular_spring_y/enabled`

Тип `bool` · Запись `set_flag_y` · Чтение `get_flag_y` · По умолчанию `false`

Включает действие угловой пружины по локальной оси Y.

<a id="entry-bfe5759a127789"></a>

### `angular_spring_y/equilibrium_point`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.0`

Задаёт положение равновесия угловой пружины по локальной оси Y.

<a id="entry-c45963b8db60f4"></a>

### `angular_spring_y/stiffness`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.0`

Задаёт жёсткость угловой пружины по локальной оси Y.

<a id="entry-c4b16ae94d0b89"></a>

### `angular_spring_z/damping`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.0`

Задаёт коэффициент затухания угловой пружины по локальной оси Z.

<a id="entry-365dd2c640893d"></a>

### `angular_spring_z/enabled`

Тип `bool` · Запись `set_flag_z` · Чтение `get_flag_z` · По умолчанию `false`

Включает действие угловой пружины по локальной оси Z.

<a id="entry-6687fedb0441db"></a>

### `angular_spring_z/equilibrium_point`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.0`

Задаёт положение равновесия угловой пружины по локальной оси Z.

<a id="entry-2bc8184e9b90a3"></a>

### `angular_spring_z/stiffness`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.0`

Задаёт жёсткость угловой пружины по локальной оси Z.

<a id="entry-a71defeae25c6e"></a>

### `linear_limit_x/damping`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `1.0`

Величина затухания, происходящего при движении по оси X.

<a id="entry-9afa24c3827f58"></a>

### `linear_limit_x/enabled`

Тип `bool` · Запись `set_flag_x` · Чтение `get_flag_x` · По умолчанию `true`

Если `true`, линейное движение по оси X ограничено.

<a id="entry-d749877d7db419"></a>

### `linear_limit_x/lower_distance`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.0`

Минимальная разница между точками поворота по оси X.

<a id="entry-7e2f6cb9ec56d8"></a>

### `linear_limit_x/restitution`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.5`

Величина восстановления движения по оси X. Чем ниже, тем больше теряется импульс.

<a id="entry-a5b6cee492900b"></a>

### `linear_limit_x/softness`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.7`

Коэффициент, применяемый к движению по оси X. Чем меньше, тем медленнее движение.

<a id="entry-c130f63f4638e6"></a>

### `linear_limit_x/upper_distance`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.0`

Максимальная разница между точками поворота по оси X.

<a id="entry-af330b8164533a"></a>

### `linear_limit_y/damping`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `1.0`

Величина затухания, происходящего при движении по оси Y.

<a id="entry-d983b6b4747428"></a>

### `linear_limit_y/enabled`

Тип `bool` · Запись `set_flag_y` · Чтение `get_flag_y` · По умолчанию `true`

Если `true`, линейное движение по оси Y ограничено.

<a id="entry-5de957afc11e11"></a>

### `linear_limit_y/lower_distance`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.0`

Минимальная разница между точками поворота по оси Y.

<a id="entry-e9b35d4b37e539"></a>

### `linear_limit_y/restitution`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.5`

Величина восстановления движения по оси Y. Чем ниже, тем больше теряется импульс.

<a id="entry-ac1d2be3542bc5"></a>

### `linear_limit_y/softness`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.7`

Коэффициент, применяемый к движению по оси Y. Чем меньше, тем медленнее движение.

<a id="entry-11fcceecfb14b7"></a>

### `linear_limit_y/upper_distance`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.0`

Максимальная разница между точками поворота по оси Y.

<a id="entry-7f9a18a6cfb03d"></a>

### `linear_limit_z/damping`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `1.0`

Величина демпфирования, происходящего при движении по оси Z.

<a id="entry-e25a5baa3b1431"></a>

### `linear_limit_z/enabled`

Тип `bool` · Запись `set_flag_z` · Чтение `get_flag_z` · По умолчанию `true`

Если `true`, линейное движение по оси Z ограничено.

<a id="entry-aeed19d2c7917b"></a>

### `linear_limit_z/lower_distance`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.0`

Минимальная разница между точками поворота по оси Z.

<a id="entry-c7adab6e6f32fe"></a>

### `linear_limit_z/restitution`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.5`

Величина восстановления при движении по оси Z. Чем ниже, тем больше теряется импульс.

<a id="entry-2f81ae7cc22430"></a>

### `linear_limit_z/softness`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.7`

Коэффициент, применяемый к движению по оси Z. Чем меньше, тем медленнее движение.

<a id="entry-4f2b841956aeb6"></a>

### `linear_limit_z/upper_distance`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.0`

Максимальная разница между точками поворота по оси Z.

<a id="entry-369b006a0112a1"></a>

### `linear_motor_x/enabled`

Тип `bool` · Запись `set_flag_x` · Чтение `get_flag_x` · По умолчанию `false`

Если `true`, то на оси X есть линейный двигатель. Он попытается достичь целевой скорости, оставаясь в пределах силы.

<a id="entry-2678e53c7fbb5b"></a>

### `linear_motor_x/force_limit`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.0`

Максимальная сила, которую линейный двигатель может приложить по оси X, пытаясь достичь целевой скорости.

<a id="entry-d5f207301688e0"></a>

### `linear_motor_x/target_velocity`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.0`

Скорость, которую линейный двигатель будет пытаться достичь по оси X.

<a id="entry-074cde7388988c"></a>

### `linear_motor_y/enabled`

Тип `bool` · Запись `set_flag_y` · Чтение `get_flag_y` · По умолчанию `false`

Если `true`, то на оси Y есть линейный двигатель. Он попытается достичь целевой скорости, оставаясь в пределах силы.

<a id="entry-12968ef9e195da"></a>

### `linear_motor_y/force_limit`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.0`

Максимальная сила, которую линейный двигатель может приложить по оси Y, пытаясь достичь целевой скорости.

<a id="entry-1ea41516f25e7e"></a>

### `linear_motor_y/target_velocity`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.0`

Скорость, которую линейный двигатель будет пытаться достичь по оси Y.

<a id="entry-ca0997478bdaf4"></a>

### `linear_motor_z/enabled`

Тип `bool` · Запись `set_flag_z` · Чтение `get_flag_z` · По умолчанию `false`

Если `true`, то на оси Z есть линейный двигатель. Он попытается достичь целевой скорости, оставаясь в пределах силы.

<a id="entry-1b6579bc3ba2b8"></a>

### `linear_motor_z/force_limit`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.0`

Максимальная сила, которую линейный двигатель может приложить к оси Z, пытаясь достичь целевой скорости.

<a id="entry-9b466670d5eca5"></a>

### `linear_motor_z/target_velocity`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.0`

Скорость, которую линейный двигатель будет пытаться достичь по оси Z.

<a id="entry-08725c891de5a0"></a>

### `linear_spring_x/damping`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.01`

Задаёт коэффициент затухания линейной пружины по локальной оси X.

<a id="entry-cae4eb54532f4f"></a>

### `linear_spring_x/enabled`

Тип `bool` · Запись `set_flag_x` · Чтение `get_flag_x` · По умолчанию `false`

Включает действие линейной пружины по локальной оси X.

<a id="entry-7f471fac533e06"></a>

### `linear_spring_x/equilibrium_point`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.0`

Задаёт положение равновесия линейной пружины по локальной оси X.

<a id="entry-9cd02cbb93a5de"></a>

### `linear_spring_x/stiffness`

Тип `float` · Запись `set_param_x` · Чтение `get_param_x` · По умолчанию `0.01`

Задаёт жёсткость линейной пружины по локальной оси X.

<a id="entry-f2ac07c476d8be"></a>

### `linear_spring_y/damping`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.01`

Задаёт коэффициент затухания линейной пружины по локальной оси Y.

<a id="entry-302fa8734ed790"></a>

### `linear_spring_y/enabled`

Тип `bool` · Запись `set_flag_y` · Чтение `get_flag_y` · По умолчанию `false`

Включает действие линейной пружины по локальной оси Y.

<a id="entry-505e8e4e1d9eb6"></a>

### `linear_spring_y/equilibrium_point`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.0`

Задаёт положение равновесия линейной пружины по локальной оси Y.

<a id="entry-3e58b5c50612cc"></a>

### `linear_spring_y/stiffness`

Тип `float` · Запись `set_param_y` · Чтение `get_param_y` · По умолчанию `0.01`

Задаёт жёсткость линейной пружины по локальной оси Y.

<a id="entry-56257f06beafcf"></a>

### `linear_spring_z/damping`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.01`

Задаёт коэффициент затухания линейной пружины по локальной оси Z.

<a id="entry-cf423edbc7a9d0"></a>

### `linear_spring_z/enabled`

Тип `bool` · Запись `set_flag_z` · Чтение `get_flag_z` · По умолчанию `false`

Включает действие линейной пружины по локальной оси Z.

<a id="entry-00fe7e33e88518"></a>

### `linear_spring_z/equilibrium_point`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.0`

Задаёт положение равновесия линейной пружины по локальной оси Z.

<a id="entry-0160edb01d6ef0"></a>

### `linear_spring_z/stiffness`

Тип `float` · Запись `set_param_z` · Чтение `get_param_z` · По умолчанию `0.01`

Задаёт жёсткость линейной пружины по локальной оси Z.

## Константы и перечисления

<a id="entry-5d12c03e28d475"></a>

### `PARAM_LINEAR_LOWER_LIMIT`

Значение `0` · Перечисление `Param`

Минимальная разница между осями точек поворота.

<a id="entry-bd629decf24db1"></a>

### `PARAM_LINEAR_UPPER_LIMIT`

Значение `1` · Перечисление `Param`

Максимальная разница между осями точек поворота.

<a id="entry-5c7d76c91ad833"></a>

### `PARAM_LINEAR_LIMIT_SOFTNESS`

Значение `2` · Перечисление `Param`

Фактор, применяемый к движению по осям. Чем ниже, тем медленнее движение.

<a id="entry-7a93d1ab123d89"></a>

### `PARAM_LINEAR_RESTITUTION`

Значение `3` · Перечисление `Param`

Величина восстановления движения осей. Чем ниже, тем больше теряется импульс.

<a id="entry-5cfac888a0a2da"></a>

### `PARAM_LINEAR_DAMPING`

Значение `4` · Перечисление `Param`

Величина амортизации, происходящего при линейном движении по осям.

<a id="entry-bc55a773495c57"></a>

### `PARAM_LINEAR_MOTOR_TARGET_VELOCITY`

Значение `5` · Перечисление `Param`

Скорость, которую будет пытаться достичь линейный двигатель.

<a id="entry-97499d2c0c0a6c"></a>

### `PARAM_LINEAR_MOTOR_FORCE_LIMIT`

Значение `6` · Перечисление `Param`

Максимальная сила, которую будет прилагать линейный двигатель, пытаясь достичь целевой скорости.

<a id="entry-b5aca4bd29b365"></a>

### `PARAM_LINEAR_SPRING_STIFFNESS`

Значение `7` · Перечисление `Param`

Выбирает коэффициент жёсткости линейной пружины соединения.

<a id="entry-58df910a437e3b"></a>

### `PARAM_LINEAR_SPRING_DAMPING`

Значение `8` · Перечисление `Param`

Выбирает коэффициент затухания линейной пружины соединения.

<a id="entry-45c7ab8b3a212d"></a>

### `PARAM_LINEAR_SPRING_EQUILIBRIUM_POINT`

Значение `9` · Перечисление `Param`

Выбирает положение равновесия линейной пружины соединения.

<a id="entry-6a2d0c8ea07ba3"></a>

### `PARAM_ANGULAR_LOWER_LIMIT`

Значение `10` · Перечисление `Param`

Минимальное вращение в отрицательном направлении для освобождения и вращения вокруг осей.

<a id="entry-e38133e0a3163e"></a>

### `PARAM_ANGULAR_UPPER_LIMIT`

Значение `11` · Перечисление `Param`

Минимальное вращение в положительном направлении для освобождения и вращения вокруг осей.

<a id="entry-12fc966994b19f"></a>

### `PARAM_ANGULAR_LIMIT_SOFTNESS`

Значение `12` · Перечисление `Param`

Скорость всех вращений по осям.

<a id="entry-adbdb858627ce9"></a>

### `PARAM_ANGULAR_DAMPING`

Значение `13` · Перечисление `Param`

Величина вращательной амортизации по осям. Чем ниже, тем больше амортизация.

<a id="entry-dde8b1aaecbf40"></a>

### `PARAM_ANGULAR_RESTITUTION`

Значение `14` · Перечисление `Param`

Количество вращательного восстановления по осям. Чем ниже, тем больше происходит восстановление.

<a id="entry-d9d9e469aec086"></a>

### `PARAM_ANGULAR_FORCE_LIMIT`

Значение `15` · Перечисление `Param`

Максимальное значение силы, которое может возникнуть при вращении вокруг осей.

<a id="entry-6321bbcea2a01e"></a>

### `PARAM_ANGULAR_ERP`

Значение `16` · Перечисление `Param`

При вращении по осям этот коэффициент допуска погрешности определяет, насколько замедляется коррекция. Чем ниже, тем медленнее.

<a id="entry-418abf1ed3c58c"></a>

### `PARAM_ANGULAR_MOTOR_TARGET_VELOCITY`

Значение `17` · Перечисление `Param`

Целевая скорость двигателя по осям.

<a id="entry-b8a91c29a99799"></a>

### `PARAM_ANGULAR_MOTOR_FORCE_LIMIT`

Значение `18` · Перечисление `Param`

Максимальное ускорение двигателя по осям.

<a id="entry-335240e05c9bc6"></a>

### `PARAM_ANGULAR_SPRING_STIFFNESS`

Значение `19` · Перечисление `Param`

Выбирает коэффициент жёсткости угловой пружины соединения.

<a id="entry-195a68e872308c"></a>

### `PARAM_ANGULAR_SPRING_DAMPING`

Значение `20` · Перечисление `Param`

Выбирает коэффициент затухания угловой пружины соединения.

<a id="entry-b0b14e14e3021e"></a>

### `PARAM_ANGULAR_SPRING_EQUILIBRIUM_POINT`

Значение `21` · Перечисление `Param`

Выбирает положение равновесия угловой пружины соединения.

<a id="entry-ce22d4a8c6f733"></a>

### `PARAM_MAX`

Значение `22` · Перечисление `Param`

Представляет размер перечисления `Param`.

<a id="entry-e91f4f22332862"></a>

### `FLAG_ENABLE_LINEAR_LIMIT`

Значение `0` · Перечисление `Flag`

Если включено, линейное движение возможно в заданных пределах.

<a id="entry-08eab6cca28868"></a>

### `FLAG_ENABLE_ANGULAR_LIMIT`

Значение `1` · Перечисление `Flag`

Если включено, вращательное движение возможно в заданных пределах.

<a id="entry-e044c96788ca34"></a>

### `FLAG_ENABLE_LINEAR_SPRING`

Значение `3` · Перечисление `Flag`

Управляет включением линейной пружины соединения.

<a id="entry-d71d0581e186ee"></a>

### `FLAG_ENABLE_ANGULAR_SPRING`

Значение `2` · Перечисление `Flag`

Управляет включением угловой пружины соединения.

<a id="entry-3641e20e9c5cc2"></a>

### `FLAG_ENABLE_MOTOR`

Значение `4` · Перечисление `Flag`

Если эта функция включена, по этим осям вращается двигатель.

<a id="entry-2f0762a5db2a53"></a>

### `FLAG_ENABLE_LINEAR_MOTOR`

Значение `5` · Перечисление `Flag`

Если эта функция включена, по этим осям работает линейный двигатель.

<a id="entry-cb1d698966d0d3"></a>

### `FLAG_MAX`

Значение `6` · Перечисление `Flag`

Представляет размер перечисления `Flag`.

## Реализация в исходниках

- [scene/3d/physics/joints/generic_6dof_joint_3d.cpp](../source/scene/56229fa6d14524.html)
