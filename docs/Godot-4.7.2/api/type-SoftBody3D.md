# SoftBody3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [MeshInstance3D](type-MeshInstance3D.md) → [GeometryInstance3D](type-GeometryInstance3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SoftBody3D.xml)

Деформируемая 3D физическая сетка.

Деформируемая 3D-физическая сетка. Используется для создания эластичных или деформируемых объектов, таких как ткань, резина или другие гибкие материалы.
Кроме того, [SoftBody3D](type-SoftBody3D.md) подвержен влиянию сил ветра, определенных в [Area3D](type-Area3D.md) (см. `Area3D.wind_source_path`, `Area3D.wind_force_magnitude` и `Area3D.wind_attenuation_factor`).
**Примечание:** Рекомендуется использовать Jolt Physics при использовании [SoftBody3D](type-SoftBody3D.md) вместо GodotPhysics3D по умолчанию, так как реализация мягкого тела Jolt Physics быстрее и надежнее. Вы можете переключить физический движок с помощью настройки проекта `ProjectSettings.physics/3d/physics_engine`.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [SoftBody](../manual/tutorials/physics/soft_body.html)

## Методы

<a id="entry-4a9efde4710775"></a>

### `add_collision_exception_with(body: Node) → void`

[soft_body_3d.cpp, строка 621](../source/scene/02821cb3e2efc1.html#f42)

Добавляет тело в список тел, с которыми данное тело не может столкнуться.

<a id="entry-239b1d70fb1aad"></a>

### `apply_central_force(force: Vector3) → void`

[soft_body_3d.cpp, строка 707](../source/scene/02821cb3e2efc1.html#f62)

Распределяет и применяет силу ко всем точкам. Сила зависит от времени и должна применяться при каждом обновлении физики.

<a id="entry-4241ced724a944"></a>

### `apply_central_impulse(impulse: Vector3) → void`

[soft_body_3d.cpp, строка 703](../source/scene/02821cb3e2efc1.html#f61)

Распределяет и применяет импульс ко всем точкам.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").

<a id="entry-89187604ec6e37"></a>

### `apply_force(point_index: int, force: Vector3) → void`

[soft_body_3d.cpp, строка 699](../source/scene/02821cb3e2efc1.html#f60)

Прикладывает силу к точке. Сила зависит от времени и должна применяться при каждом обновлении физики.

<a id="entry-3288decf8da3c1"></a>

### `apply_impulse(point_index: int, impulse: Vector3) → void`

[soft_body_3d.cpp, строка 695](../source/scene/02821cb3e2efc1.html#f59)

Применяет импульс к точке.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").

<a id="entry-ae3834b9d4806e"></a>

### `get_collision_exceptions() → PhysicsBody3D[]`

[soft_body_3d.cpp, строка 608](../source/scene/02821cb3e2efc1.html#f41)

Возвращает массив узлов, которые были добавлены как исключения столкновений для этого тела.

<a id="entry-ad2771b99ac719"></a>

### `get_collision_layer_value(layer_number: int) → bool`

[soft_body_3d.cpp, строка 549](../source/scene/02821cb3e2efc1.html#f32)

Модификаторы `const`

Возвращает, включен ли указанный слой `collision_layer`, учитывая `layer_number` от 1 до 32.

<a id="entry-fdf8af2c3b5c0d"></a>

### `get_collision_mask_value(layer_number: int) → bool`

[soft_body_3d.cpp, строка 567](../source/scene/02821cb3e2efc1.html#f34)

Модификаторы `const`

Возвращает, включен ли указанный слой `collision_mask`, учитывая `layer_number` от 1 до 32.

<a id="entry-5e826991a98b53"></a>

### `get_physics_rid() → RID`

[soft_body_3d.h, строка 135](../source/scene/ba2d3aba5f3d13.html#f1)

Модификаторы `const`

Возвращает внутренний [RID](type-RID.md), используемый [PhysicsServer3D](type-PhysicsServer3D.md) для этого тела.

<a id="entry-0da0d675475f41"></a>

### `get_point_transform(point_index: int) → Vector3`

[soft_body_3d.cpp, строка 691](../source/scene/02821cb3e2efc1.html#f58)

Возвращает локальное смещение вершины в массиве поверхности.

<a id="entry-807bac0e061507"></a>

### `is_point_pinned(point_index: int) → bool`

[soft_body_3d.cpp, строка 726](../source/scene/02821cb3e2efc1.html#f65)

Модификаторы `const`

Возвращает `true`, если вершина установлена в закрепленное состояние.

<a id="entry-ceca90e0620e0c"></a>

### `remove_collision_exception_with(body: Node) → void`

[soft_body_3d.cpp, строка 628](../source/scene/02821cb3e2efc1.html#f43)

Удаляет тело из списка тел, с которыми данное тело не может столкнуться.

<a id="entry-7649d7348af315"></a>

### `set_collision_layer_value(layer_number: int, value: bool) → void`

[soft_body_3d.cpp, строка 537](../source/scene/02821cb3e2efc1.html#f31)

На основе `value` включает или отключает указанный слой в `collision_layer`, учитывая `layer_number` от 1 до 32.

<a id="entry-d679c230eb003a"></a>

### `set_collision_mask_value(layer_number: int, value: bool) → void`

[soft_body_3d.cpp, строка 555](../source/scene/02821cb3e2efc1.html#f33)

На основе `value` включает или отключает указанный слой в `collision_mask` при заданном `layer_number` от 1 до 32.

<a id="entry-639398072a6a2f"></a>

### `set_point_pinned(point_index: int, pinned: bool, attachment_path: NodePath = NodePath(""), insert_at: int = -1) → void`

Устанавливает состояние закрепления вершины поверхности. Когда установлено значение `true`, необязательный параметр `attachment_path` может определить [Node3D](type-Node3D.md), к которому будет прикреплена закрепленная вершина.

## Свойства

<a id="entry-21af4aaa5736c1"></a>

### `collision_layer`

Тип `int` · Запись `set_collision_layer` · Чтение `get_collision_layer` · По умолчанию `1`

Физические слои этого SoftBody3D**is in** (находится в). Коллизионные объекты могут существовать в одном или нескольких из 32 различных слоев. См. также `collision_mask`.
**Примечание:** Объект A может обнаружить контакт с объектом B только в том случае, если объект B находится в любом из слоев, которые сканирует объект A. Дополнительную информацию см. в разделе [Слои и маски столкновений.](../manual/tutorials/physics/physics_introduction.html#collision-layers-and-masks) в документации.

<a id="entry-ff21bb380e3399"></a>

### `collision_mask`

Тип `int` · Запись `set_collision_mask` · Чтение `get_collision_mask` · По умолчанию `1`

Физические слои этого SoftBody3D **scans**. Коллизионные объекты могут сканировать один или несколько из 32 различных слоев. Смотрите также `collision_layer`.
**Примечание:** Объект A может обнаружить контакт с объектом B только если объект B находится в любом из слоев, которые сканирует объект A. Дополнительную информацию можно посмотреть в документации, перейдя по ссылке [Collision layers and masks](../manual/tutorials/physics/physics_introduction.html#collision-layers-and-masks).

<a id="entry-6176b1ff5118c3"></a>

### `damping_coefficient`

Тип `float` · Запись `set_damping_coefficient` · Чтение `get_damping_coefficient` · По умолчанию `0.01`

Коэффициент демпфирования тела. Более высокие значения будут более заметно замедлять тело при приложении сил.

<a id="entry-1d1806854e8269"></a>

### `disable_mode`

Тип `int` · Запись `set_disable_mode` · Чтение `get_disable_mode` · Перечисление `SoftBody3D.DisableMode` · По умолчанию `0`

Определяет поведение в физике, когда `Node.process_mode` установлен в `Node.PROCESS_MODE_DISABLED`.

<a id="entry-d0a127d8787a77"></a>

### `drag_coefficient`

Тип `float` · Запись `set_drag_coefficient` · Чтение `get_drag_coefficient` · По умолчанию `0.0`

Коэффициент сопротивления тела. Более высокие значения увеличивают сопротивление воздуха этого тела.
**Примечание:** Это значение в настоящее время не используется реализацией физики Godot по умолчанию.

<a id="entry-faa14f49c77de4"></a>

### `linear_stiffness`

Тип `float` · Запись `set_linear_stiffness` · Чтение `get_linear_stiffness` · По умолчанию `0.5`

Более высокие значения приведут к более жесткому телу, а более низкие значения повысят способность тела гнуться. Значение может быть в диапазоне от ` 0.0 ` до ` 1.0 ` (включительно).

<a id="entry-da73781cc7d80e"></a>

### `parent_collision_ignore`

Тип `NodePath` · Запись `set_parent_collision_ignore` · Чтение `get_parent_collision_ignore` · По умолчанию `NodePath("")`

[NodePath](type-NodePath.md) к [CollisionObject3D](type-CollisionObject3D.md), из которого SoftBody3D должен избегать пересечения.

<a id="entry-7d345f071fcd3f"></a>

### `pressure_coefficient`

Тип `float` · Запись `set_pressure_coefficient` · Чтение `get_pressure_coefficient` · По умолчанию `0.0`

Коэффициент давления этого мягкого тела. Имитирует нарастание давления изнутри этого тела. Более высокие значения увеличивают силу этого эффекта.

<a id="entry-014c96e93fd3ca"></a>

### `ray_pickable`

Тип `bool` · Запись `set_ray_pickable` · Чтение `is_ray_pickable` · По умолчанию `true`

Если `true`, [SoftBody3D](type-SoftBody3D.md) будет реагировать на [RayCast3D](type-RayCast3D.md).

<a id="entry-f988071e704a68"></a>

### `shrinking_factor`

Тип `float` · Запись `set_shrinking_factor` · Чтение `get_shrinking_factor` · По умолчанию `0.0`

Масштабирует оставшиеся длины ограничений ребер [SoftBody3D](type-SoftBody3D.md). Положительные значения сжимают сетку, а отрицательные расширяют ее. Например, значение `0.1` сокращает края сетки на 10%, а `-0.1` расширяет края на 10%.
**Примечание:** `shrinking_factor` лучше всего использовать на поверхностных сетках с закрепленными точками.

<a id="entry-0c65f45f528026"></a>

### `simulation_precision`

Тип `int` · Запись `set_simulation_precision` · Чтение `get_simulation_precision` · По умолчанию `5`

Увеличение этого значения улучшит результаты моделирования, но может повлиять на производительность. Используйте с осторожностью.

<a id="entry-aae6b8010f96e9"></a>

### `total_mass`

Тип `float` · Запись `set_total_mass` · Чтение `get_total_mass` · По умолчанию `1.0`

Масса SoftBody3D.

## Константы и перечисления

<a id="entry-f550b44849597c"></a>

### `DISABLE_MODE_REMOVE`

Значение `0` · Перечисление `DisableMode`

Когда `Node.process_mode` установлен в `Node.PROCESS_MODE_DISABLED`, объект [SoftBody3D](type-SoftBody3D.md) удаляется из физического моделирования, чтобы остановить все физические взаимодействия с ним.
Автоматически добавляется обратно в физическое моделирование, когда [Node](type-Node.md) обрабатывается снова.

<a id="entry-fe1a9454503fc5"></a>

### `DISABLE_MODE_KEEP_ACTIVE`

Значение `1` · Перечисление `DisableMode`

Если `Node.process_mode` установлен в `Node.PROCESS_MODE_DISABLED`, это не влияет на физическую симуляцию.

## Дополнительные методы в дампе Windows

<a id="entry-4739d49795b28d"></a>

### `set_collision_mask(collision_mask: int) → void`

[soft_body_3d.cpp, строка 519](../source/scene/02821cb3e2efc1.html#f27)

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

[soft_body_3d.cpp, строка 524](../source/scene/02821cb3e2efc1.html#f28)

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a2f3e491760675"></a>

### `set_collision_layer(collision_layer: int) → void`

[soft_body_3d.cpp, строка 528](../source/scene/02821cb3e2efc1.html#f29)

Записывает значение свойства `collision_layer`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-62cc84f405b740"></a>

### `get_collision_layer() → int`

[soft_body_3d.cpp, строка 533](../source/scene/02821cb3e2efc1.html#f30)

Возвращает значение свойства `collision_layer`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0e1cd1a9c3bbbc"></a>

### `set_parent_collision_ignore(parent_collision_ignore: NodePath) → void`

[soft_body_3d.cpp, строка 589](../source/scene/02821cb3e2efc1.html#f37)

Записывает значение свойства `parent_collision_ignore`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6287269dc7ecb4"></a>

### `get_parent_collision_ignore() → NodePath`

[soft_body_3d.cpp, строка 593](../source/scene/02821cb3e2efc1.html#f38)

Возвращает значение свойства `parent_collision_ignore`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b74416664f0adf"></a>

### `set_disable_mode(mode: enum::SoftBody3D.DisableMode) → void`

[soft_body_3d.cpp, строка 573](../source/scene/02821cb3e2efc1.html#f35)

Записывает значение свойства `disable_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0dadf0dbe5717b"></a>

### `get_disable_mode() → enum::SoftBody3D.DisableMode`

[soft_body_3d.cpp, строка 585](../source/scene/02821cb3e2efc1.html#f36)

Возвращает значение свойства `disable_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5874e94efa4332"></a>

### `set_simulation_precision(simulation_precision: int) → void`

[soft_body_3d.cpp, строка 639](../source/scene/02821cb3e2efc1.html#f45)

Записывает значение свойства `simulation_precision`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8821acbfb81f54"></a>

### `get_simulation_precision() → int`

[soft_body_3d.cpp, строка 635](../source/scene/02821cb3e2efc1.html#f44)

Возвращает значение свойства `simulation_precision`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9a09eff1c6684a"></a>

### `set_total_mass(mass: float) → void`

[soft_body_3d.cpp, строка 647](../source/scene/02821cb3e2efc1.html#f47)

Записывает значение свойства `total_mass`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4a462b9928394e"></a>

### `get_total_mass() → float`

[soft_body_3d.cpp, строка 643](../source/scene/02821cb3e2efc1.html#f46)

Возвращает значение свойства `total_mass`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dc9d69485a5ab7"></a>

### `set_linear_stiffness(linear_stiffness: float) → void`

[soft_body_3d.cpp, строка 651](../source/scene/02821cb3e2efc1.html#f48)

Записывает значение свойства `linear_stiffness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8a88c80749f977"></a>

### `get_linear_stiffness() → float`

[soft_body_3d.cpp, строка 655](../source/scene/02821cb3e2efc1.html#f49)

Возвращает значение свойства `linear_stiffness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-09badfe2fefd88"></a>

### `set_shrinking_factor(shrinking_factor: float) → void`

[soft_body_3d.cpp, строка 659](../source/scene/02821cb3e2efc1.html#f50)

Записывает значение свойства `shrinking_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-13169d5a90e531"></a>

### `get_shrinking_factor() → float`

[soft_body_3d.cpp, строка 663](../source/scene/02821cb3e2efc1.html#f51)

Возвращает значение свойства `shrinking_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bb0e1349ee9125"></a>

### `set_pressure_coefficient(pressure_coefficient: float) → void`

[soft_body_3d.cpp, строка 671](../source/scene/02821cb3e2efc1.html#f53)

Записывает значение свойства `pressure_coefficient`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0def90feb5659b"></a>

### `get_pressure_coefficient() → float`

[soft_body_3d.cpp, строка 667](../source/scene/02821cb3e2efc1.html#f52)

Возвращает значение свойства `pressure_coefficient`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d9ba4a9f067da9"></a>

### `set_damping_coefficient(damping_coefficient: float) → void`

[soft_body_3d.cpp, строка 679](../source/scene/02821cb3e2efc1.html#f55)

Записывает значение свойства `damping_coefficient`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-328be7b8af9373"></a>

### `get_damping_coefficient() → float`

[soft_body_3d.cpp, строка 675](../source/scene/02821cb3e2efc1.html#f54)

Возвращает значение свойства `damping_coefficient`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bdaae8eb695b70"></a>

### `set_drag_coefficient(drag_coefficient: float) → void`

[soft_body_3d.cpp, строка 687](../source/scene/02821cb3e2efc1.html#f57)

Записывает значение свойства `drag_coefficient`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-88afa7810ffbcd"></a>

### `get_drag_coefficient() → float`

[soft_body_3d.cpp, строка 683](../source/scene/02821cb3e2efc1.html#f56)

Возвращает значение свойства `drag_coefficient`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-deddc5811710bb"></a>

### `set_ray_pickable(ray_pickable: bool) → void`

[soft_body_3d.cpp, строка 730](../source/scene/02821cb3e2efc1.html#f66)

Записывает значение свойства `ray_pickable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3d24bf8d91d403"></a>

### `is_ray_pickable() → bool`

[soft_body_3d.cpp, строка 735](../source/scene/02821cb3e2efc1.html#f67)

Возвращает значение свойства `ray_pickable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/physics/soft_body_3d.compat.inc](../source/scene/2682849a68a7a3.html)
- [scene/3d/physics/soft_body_3d.cpp](../source/scene/02821cb3e2efc1.html)
- [scene/3d/physics/soft_body_3d.h](../source/scene/ba2d3aba5f3d13.html)
