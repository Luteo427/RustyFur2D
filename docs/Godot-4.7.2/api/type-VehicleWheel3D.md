# VehicleWheel3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/VehicleWheel3D.xml)

Физическое 3D-тело для [VehicleBody3D](type-VehicleBody3D.md), имитирующее поведение колеса.

Узел, используемый как дочерний элемент родительского элемента [VehicleBody3D](type-VehicleBody3D.md) для моделирования поведения одного из его колес. Этот узел также действует как коллайдер для определения, касается ли колесо поверхности.
**Примечание:** Этот класс имеет известные проблемы и не предназначен для предоставления реалистичной трехмерной физики транспортного средства. Если вам нужна расширенная физика транспортного средства, вам может потребоваться написать собственную интеграцию физики с использованием другого класса [PhysicsBody3D](type-PhysicsBody3D.md).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [3D Truck Town Demo](https://godotengine.org/asset-library/asset/2752)

## Методы

<a id="entry-61c1602213cb10"></a>

### `get_contact_body() → Node3D`

[vehicle_body_3d.cpp, строка 267](../source/scene/f4e8dc9b6a8f06.html#f29)

Модификаторы `const`

Возвращает узел контактирующего тела, если он допустим в дереве, как [Node3D](type-Node3D.md). В данный момент [GridMap](type-GridMap.md) не поддерживается, поэтому узел всегда будет иметь тип [PhysicsBody3D](type-PhysicsBody3D.md).
Возвращает `null`, если колесо не контактирует с поверхностью или контактирующее тело не является [PhysicsBody3D](type-PhysicsBody3D.md).

<a id="entry-f4f9778cfbed44"></a>

### `get_contact_normal() → Vector3`

[vehicle_body_3d.cpp, строка 263](../source/scene/f4e8dc9b6a8f06.html#f28)

Модификаторы `const`

Возвращает нормаль столкновения подвески в мировом пространстве, если колесо находится в контакте. Если колесо не находится в контакте ни с чем, возвращает вектор, направленный прямо вдоль оси подвески к транспортному средству в мировом пространстве.

<a id="entry-76791407c9c7e8"></a>

### `get_contact_point() → Vector3`

[vehicle_body_3d.cpp, строка 259](../source/scene/f4e8dc9b6a8f06.html#f27)

Модификаторы `const`

Возвращает точку столкновения подвески в мировом пространстве, если колесо находится в контакте. Если колесо не находится в контакте ни с чем, возвращает максимальную точку луча колеса, отбрасываемого в мировом пространстве, которая определяется как `wheel_rest_length + wheel_radius`.

<a id="entry-b0d16a25afac5c"></a>

### `get_rpm() → float`

[vehicle_body_3d.cpp, строка 388](../source/scene/f4e8dc9b6a8f06.html#f42)

Модификаторы `const`

Возвращает скорость вращения колеса в оборотах в минуту.

<a id="entry-beb38052f919be"></a>

### `get_skidinfo() → float`

[vehicle_body_3d.cpp, строка 384](../source/scene/f4e8dc9b6a8f06.html#f41)

Модификаторы `const`

Возвращает значение от 0,0 до 1,0, которое указывает, буксует ли это колесо. 0,0 — буксует (колесо потеряло сцепление, например, обледеневшая дорога), 1,0 — не буксует (колесо имеет полное сцепление, например, сухая асфальтовая дорога).

<a id="entry-3b24d12d4c6dbc"></a>

### `is_in_contact() → bool`

[vehicle_body_3d.cpp, строка 255](../source/scene/f4e8dc9b6a8f06.html#f26)

Модификаторы `const`

Возвращает `true`, если это колесо контактирует с поверхностью.

## Свойства

<a id="entry-665bf37757fafd"></a>

### `brake`

Тип `float` · Запись `set_brake` · Чтение `get_brake` · По умолчанию `0.0`

Замедляет колесо, применяя тормозное усилие. Колесо замедляется только если оно соприкасается с поверхностью. Сила, которую вам нужно применить для адекватного замедления вашего автомобиля, зависит от `RigidBody3D.mass` автомобиля. Для автомобиля с массой, установленной на 1000, попробуйте значение в диапазоне 25–30 для резкого торможения.

<a id="entry-9e66e98d7880aa"></a>

### `damping_compression`

Тип `float` · Запись `set_damping_compression` · Чтение `get_damping_compression` · По умолчанию `0.83`

Демпфирование, применяемое к пружине подвески при сжатии, то есть когда колесо движется вверх относительно автомобиля. Измеряется в ньютон-секундах на миллиметр (Н⋅с/мм) (N⋅s/mm) или мегаграммах в секунду (Мг/с)(Mg/s). Это значение должно быть между 0,0 (без демпфирования) и 1,0, но может быть и больше. Значение 0,0 означает, что автомобиль будет продолжать подпрыгивать, поскольку пружина сохраняет свою энергию. Хорошее значение для этого составляет около 0,3 для обычного автомобиля, 0,5 для гоночного автомобиля.

<a id="entry-c788d46344a148"></a>

### `damping_relaxation`

Тип `float` · Запись `set_damping_relaxation` · Чтение `get_damping_relaxation` · По умолчанию `0.88`

Демпфирование, применяемое к пружине подвески при отскоке или выдвижении, то есть когда колесо движется вниз относительно транспортного средства. Измеряется в ньютон-секундах на миллиметр (N⋅s/mm) или мегаграммах в секунду (Mg/s). Это значение должно быть между 0,0 (без демпфирования) и 1,0, но может быть и больше. Это значение всегда должно быть немного выше свойства `damping_compression`. Для значения `damping_compression` 0,3 попробуйте значение релаксации 0,5.

<a id="entry-6d93033d3407c9"></a>

### `engine_force`

Тип `float` · Запись `set_engine_force` · Чтение `get_engine_force` · По умолчанию `0.0`

Ускоряет колесо, применяя силу двигателя. Колесо ускоряется только в том случае, если оно соприкасается с поверхностью. `RigidBody3D.mass` транспортного средства влияет на ускорение транспортного средства. Для транспортного средства с массой, установленной на 1000, попробуйте значение в диапазоне 25–50 для ускорения.
**Примечание:** Моделирование не учитывает влияние передач, вам нужно будет добавить логику для этого, если вы хотите смоделировать передачи.
Отрицательное значение приведет к реверсированию колеса.

<a id="entry-f3b676bf673813"></a>

### `physics_interpolation_mode`

Тип `int` · Запись `set_physics_interpolation_mode` · Чтение `get_physics_interpolation_mode` · Переопределяет `Node` · Перечисление `Node.PhysicsInterpolationMode` · По умолчанию `2`

Свойство унаследовано от [Node](type-Node.md). Здесь приведено значение для VehicleWheel3D.

Режим интерполяции физики для данного узла. Действует только в том случае, если `ProjectSettings.physics/common/physics_interpolation` или `SceneTree.physics_interpolation` имеет значение `true`.
По умолчанию узлы наследуют режим интерполяции физики от своего родителя. Это свойство может включать или отключать интерполяцию физики индивидуально для каждого узла, независимо от режима интерполяции физики их родителей.
**Примечание:** В некоторых типах узлов, таких как [VehicleWheel3D](type-VehicleWheel3D.md), интерполяция физики отключена по умолчанию, поскольку они используют собственное решение.
**Примечание:** При телепортации узла в удалённое положение рекомендуется временно отключить интерполяцию с помощью `Node.reset_physics_interpolation` *после* перемещения узла. Это позволит избежать визуального перехода между старым и новым положением.

<a id="entry-2f8b7d4c882f84"></a>

### `steering`

Тип `float` · Запись `set_steering` · Чтение `get_steering` · По умолчанию `0.0`

Угол поворота рулевого колеса в радианах. Установка ненулевого значения приведет к повороту транспортного средства во время движения.

<a id="entry-d69b2649332dc4"></a>

### `suspension_max_force`

Тип `float` · Запись `set_suspension_max_force` · Чтение `get_suspension_max_force` · По умолчанию `6000.0`

Максимальная сила, которую может выдержать пружина. Это значение должно быть больше четверти `RigidBody3D.mass` [VehicleBody3D](type-VehicleBody3D.md), иначе пружина не выдержит вес транспортного средства. Хорошие результаты часто достигаются при значении, которое примерно в 3-4 раза больше этого числа.

<a id="entry-233a6d051b0ee6"></a>

### `suspension_stiffness`

Тип `float` · Запись `set_suspension_stiffness` · Чтение `get_suspension_stiffness` · По умолчанию `5.88`

Жесткость подвески, измеряемая в ньютонах на миллиметр (N/mm) или мегаграммах на секунду в квадрате (Mg/s²). Используйте значение ниже 50 для внедорожника, значение от 50 до 100 для гоночного автомобиля и попробуйте что-то около 200 для чего-то вроде болида Формулы-1.

<a id="entry-b37db767767f7f"></a>

### `suspension_travel`

Тип `float` · Запись `set_suspension_travel` · Чтение `get_suspension_travel` · По умолчанию `0.2`

Это расстояние, которое может пройти подвеска. Поскольку единицы Godot эквивалентны метрам, установите этот параметр относительно низким. Попробуйте значение от 0,1 до 0,3 в зависимости от типа автомобиля.

<a id="entry-99e0c2201853eb"></a>

### `use_as_steering`

Тип `bool` · Запись `set_use_as_steering` · Чтение `is_used_as_steering` · По умолчанию `false`

Если `true`, это колесо будет поворачиваться, когда автомобиль поворачивается. Это значение используется вместе с `VehicleBody3D.steering` и игнорируется, если вместо этого вы используете значение `steering` для каждого колеса.

<a id="entry-4c69ae29e71108"></a>

### `use_as_traction`

Тип `bool` · Запись `set_use_as_traction` · Чтение `is_used_as_traction` · По умолчанию `false`

Если `true`, это колесо передает силу двигателя на землю, чтобы двигать транспортное средство вперед. Это значение используется вместе с `VehicleBody3D.engine_force` и игнорируется, если вместо этого вы используете значение `engine_force` для каждого колеса.

<a id="entry-55f72b273bf3f2"></a>

### `wheel_friction_slip`

Тип `float` · Запись `set_friction_slip` · Чтение `get_friction_slip` · По умолчанию `10.5`

Это определяет, насколько сильное сцепление имеет это колесо. Оно сочетается с настройкой трения поверхности, с которой соприкасается колесо. 0,0 означает отсутствие сцепления, 1,0 — нормальное сцепление. Для настройки дрифт-кара попробуйте установить сцепление задних колес немного ниже, чем передних, или используйте меньшее значение для имитации износа шин.
Лучше всего установить это значение на 1,0 при начале.

<a id="entry-87a8fdfdef3eb4"></a>

### `wheel_radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `0.5`

Радиус колеса в метрах.

<a id="entry-519d0e19bcdfd5"></a>

### `wheel_rest_length`

Тип `float` · Запись `set_suspension_rest_length` · Чтение `get_suspension_rest_length` · По умолчанию `0.15`

Это расстояние в метрах, на которое опускается колесо от исходной точки. Не устанавливайте это значение на 0,0 и не перемещайте колесо в положение, вместо этого переместите исходную точку вашего колеса (гизмо в Godot) в положение, которое колесо займет при достижении дна, затем используйте длину покоя, чтобы переместить колесо в положение, в котором оно должно быть, когда автомобиль находится в состоянии покоя.

<a id="entry-5b11f688ad28eb"></a>

### `wheel_roll_influence`

Тип `float` · Запись `set_roll_influence` · Чтение `get_roll_influence` · По умолчанию `0.1`

Это значение влияет на крен вашего автомобиля. Если установлено значение 1,0 для всех колес, ваш автомобиль будет сопротивляться крену кузова, в то время как значение 0,0 будет склонно к опрокидыванию.

## Дополнительные методы в дампе Windows

<a id="entry-437ea1af6dad5f"></a>

### `set_radius(length: float) → void`

[vehicle_body_3d.cpp, строка 181](../source/scene/f4e8dc9b6a8f06.html#f8)

Записывает значение свойства `wheel_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[vehicle_body_3d.cpp, строка 186](../source/scene/f4e8dc9b6a8f06.html#f9)

Возвращает значение свойства `wheel_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b02ffb02f548f8"></a>

### `set_suspension_rest_length(length: float) → void`

[vehicle_body_3d.cpp, строка 190](../source/scene/f4e8dc9b6a8f06.html#f10)

Записывает значение свойства `wheel_rest_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7dba1aee2b7732"></a>

### `get_suspension_rest_length() → float`

[vehicle_body_3d.cpp, строка 195](../source/scene/f4e8dc9b6a8f06.html#f11)

Возвращает значение свойства `wheel_rest_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aaa58fd64a73b7"></a>

### `set_suspension_travel(length: float) → void`

[vehicle_body_3d.cpp, строка 199](../source/scene/f4e8dc9b6a8f06.html#f12)

Записывает значение свойства `suspension_travel`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e880bc7acaf034"></a>

### `get_suspension_travel() → float`

[vehicle_body_3d.cpp, строка 203](../source/scene/f4e8dc9b6a8f06.html#f13)

Возвращает значение свойства `suspension_travel`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f01fb2bcacc6cf"></a>

### `set_suspension_stiffness(length: float) → void`

[vehicle_body_3d.cpp, строка 207](../source/scene/f4e8dc9b6a8f06.html#f14)

Записывает значение свойства `suspension_stiffness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d87eaf94ce8735"></a>

### `get_suspension_stiffness() → float`

[vehicle_body_3d.cpp, строка 211](../source/scene/f4e8dc9b6a8f06.html#f15)

Возвращает значение свойства `suspension_stiffness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f2bc65f2c35b2d"></a>

### `set_suspension_max_force(length: float) → void`

[vehicle_body_3d.cpp, строка 215](../source/scene/f4e8dc9b6a8f06.html#f16)

Записывает значение свойства `suspension_max_force`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4db03997fded39"></a>

### `get_suspension_max_force() → float`

[vehicle_body_3d.cpp, строка 219](../source/scene/f4e8dc9b6a8f06.html#f17)

Возвращает значение свойства `suspension_max_force`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-73d104280c7994"></a>

### `set_damping_compression(length: float) → void`

[vehicle_body_3d.cpp, строка 223](../source/scene/f4e8dc9b6a8f06.html#f18)

Записывает значение свойства `damping_compression`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e43787532c2e88"></a>

### `get_damping_compression() → float`

[vehicle_body_3d.cpp, строка 227](../source/scene/f4e8dc9b6a8f06.html#f19)

Возвращает значение свойства `damping_compression`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b6a05a632d91f1"></a>

### `set_damping_relaxation(length: float) → void`

[vehicle_body_3d.cpp, строка 231](../source/scene/f4e8dc9b6a8f06.html#f20)

Записывает значение свойства `damping_relaxation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3bea4a16eddee0"></a>

### `get_damping_relaxation() → float`

[vehicle_body_3d.cpp, строка 235](../source/scene/f4e8dc9b6a8f06.html#f21)

Возвращает значение свойства `damping_relaxation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50cb6de1dc2a64"></a>

### `set_use_as_traction(enable: bool) → void`

[vehicle_body_3d.cpp, строка 368](../source/scene/f4e8dc9b6a8f06.html#f37)

Записывает значение свойства `use_as_traction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2d00ab4daf46e6"></a>

### `is_used_as_traction() → bool`

[vehicle_body_3d.cpp, строка 372](../source/scene/f4e8dc9b6a8f06.html#f38)

Возвращает значение свойства `use_as_traction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5a8590fa9161da"></a>

### `set_use_as_steering(enable: bool) → void`

[vehicle_body_3d.cpp, строка 376](../source/scene/f4e8dc9b6a8f06.html#f39)

Записывает значение свойства `use_as_steering`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5e67ba502c1dfe"></a>

### `is_used_as_steering() → bool`

[vehicle_body_3d.cpp, строка 380](../source/scene/f4e8dc9b6a8f06.html#f40)

Возвращает значение свойства `use_as_steering`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0a572e5663d8af"></a>

### `set_friction_slip(length: float) → void`

[vehicle_body_3d.cpp, строка 239](../source/scene/f4e8dc9b6a8f06.html#f22)

Записывает значение свойства `wheel_friction_slip`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c2b3cb076db613"></a>

### `get_friction_slip() → float`

[vehicle_body_3d.cpp, строка 243](../source/scene/f4e8dc9b6a8f06.html#f23)

Возвращает значение свойства `wheel_friction_slip`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c44e22cd94b5fd"></a>

### `set_roll_influence(roll_influence: float) → void`

[vehicle_body_3d.cpp, строка 247](../source/scene/f4e8dc9b6a8f06.html#f24)

Записывает значение свойства `wheel_roll_influence`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f3fc81f0e96c37"></a>

### `get_roll_influence() → float`

[vehicle_body_3d.cpp, строка 251](../source/scene/f4e8dc9b6a8f06.html#f25)

Возвращает значение свойства `wheel_roll_influence`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c317af3962f07f"></a>

### `set_engine_force(engine_force: float) → void`

[vehicle_body_3d.cpp, строка 344](../source/scene/f4e8dc9b6a8f06.html#f31)

Записывает значение свойства `engine_force`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b409bc1384952d"></a>

### `get_engine_force() → float`

[vehicle_body_3d.cpp, строка 348](../source/scene/f4e8dc9b6a8f06.html#f32)

Возвращает значение свойства `engine_force`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-db945912bcb16c"></a>

### `set_brake(brake: float) → void`

[vehicle_body_3d.cpp, строка 352](../source/scene/f4e8dc9b6a8f06.html#f33)

Записывает значение свойства `brake`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fb8c51b5fbfe6a"></a>

### `get_brake() → float`

[vehicle_body_3d.cpp, строка 356](../source/scene/f4e8dc9b6a8f06.html#f34)

Возвращает значение свойства `brake`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d48d3bdfd00921"></a>

### `set_steering(steering: float) → void`

[vehicle_body_3d.cpp, строка 360](../source/scene/f4e8dc9b6a8f06.html#f35)

Записывает значение свойства `steering`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-589070c50a333f"></a>

### `get_steering() → float`

[vehicle_body_3d.cpp, строка 364](../source/scene/f4e8dc9b6a8f06.html#f36)

Возвращает значение свойства `steering`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/physics/vehicle_body_3d.cpp](../source/scene/f4e8dc9b6a8f06.html)
