# IterateIK3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ChainIK3D](type-ChainIK3D.md) → [IKModifier3D](type-IKModifier3D.md) → [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/IterateIK3D.xml)

[SkeletonModifier3D](type-SkeletonModifier3D.md), позволяющий приблизиться к цели путем повторения небольших вращений.

Базовый класс [SkeletonModifier3D](type-SkeletonModifier3D.md) предназначен для достижения цели путем повторения небольших вращений.
Каждая цепочка костей (настройка) имеет один эффектор, который обрабатывается в порядке списка настроек. Для каждого сустава можно установить некоторые ограничения.
**Примечание:** Все методы в этом классе принимают параметр `index`. Этот параметр указывает, какую запись в списке настроек следует вернуть, если IK имеет несколько записей (например, `settings/<index>/target_node`).

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-bd06ef198c2077"></a>

### `get_joint_limitation(index: int, joint: int) → JointLimitation3D`

[iterate_ik_3d.cpp, строка 279](../source/scene/13923cc19d660b.html#f21)

Модификаторы `const`

Возвращает ограничение по суставу в `joint` в списке суставов костной цепи.

<a id="entry-2a6aeb03774293"></a>

### `get_joint_limitation_right_axis(index: int, joint: int) → int`

[iterate_ik_3d.cpp, строка 295](../source/scene/13923cc19d660b.html#f23)

Модификаторы `const`

Перечисление результата `SkeletonModifier3D.SecondaryDirection`

Возвращает ограничение по оси правого сустава в точке `joint` в списке суставов костной цепи.

<a id="entry-46f735bbf0574f"></a>

### `get_joint_limitation_right_axis_vector(index: int, joint: int) → Vector3`

[iterate_ik_3d.cpp, строка 310](../source/scene/13923cc19d660b.html#f25)

Модификаторы `const`

Возвращает вектор правой оси ограничения сустава в точке `joint` в списке суставов костной цепи.
Если `get_joint_limitation_right_axis` равен `SkeletonModifier3D.SECONDARY_DIRECTION_NONE`, этот метод возвращает `Vector3(0, 0, 0)`.

<a id="entry-69c4c9c6067bd8"></a>

### `get_joint_limitation_rotation_offset(index: int, joint: int) → Quaternion`

[iterate_ik_3d.cpp, строка 325](../source/scene/13923cc19d660b.html#f27)

Модификаторы `const`

Возвращает смещение вращения ограничения сустава в `joint` в списке суставов цепочки костей.
Вращение выполняется в локальном пространстве, которое строится по направлению кости (как правило, от родителя к потомку) в качестве оси +Y и `get_joint_limitation_right_axis_vector` в качестве оси +X.
Если оси +X и +Y не ортогональны, ось +X неявно изменяется, чтобы сделать ее ортогональной.
Также, если длина `get_joint_limitation_right_axis_vector` равна нулю, пространство создается путем вращения эталонной позы с использованием кратчайшей дуги, которая поворачивает ось +Y эталонной позы, чтобы она соответствовала направлению кости.
В данном случае эталонной позой является поза кости непосредственно перед обработкой обратной кинематики (IK).

<a id="entry-67c3a323bc3178"></a>

### `get_joint_rotation_axis(index: int, joint: int) → int`

[iterate_ik_3d.cpp, строка 235](../source/scene/13923cc19d660b.html#f16)

Модификаторы `const`

Перечисление результата `SkeletonModifier3D.RotationAxis`

Возвращает ось вращения в `joint` в списке суставов цепочки костей.

<a id="entry-d07b4aa8e2e35d"></a>

### `get_joint_rotation_axis_vector(index: int, joint: int) → Vector3`

[iterate_ik_3d.cpp, строка 254](../source/scene/13923cc19d660b.html#f18)

Модификаторы `const`

Возвращает вектор оси вращения для указанного сустава в костной цепи. Этот вектор представляет ось, вокруг которой может вращаться сустав. Он определяется на основе оси вращения, заданной для сустава.
Если `get_joint_rotation_axis` равен `SkeletonModifier3D.ROTATION_AXIS_ALL`, этот метод возвращает `Vector3(0, 0, 0)`.

<a id="entry-cafb9ef161a13a"></a>

### `get_target_node(index: int) → NodePath`

[iterate_ik_3d.cpp, строка 215](../source/scene/13923cc19d660b.html#f14)

Модификаторы `const`

Возвращает целевой узел, до которого пытается добраться конечная кость.

<a id="entry-257ebdc23b2a82"></a>

### `set_joint_limitation(index: int, joint: int, limitation: JointLimitation3D) → void`

[iterate_ik_3d.cpp, строка 268](../source/scene/13923cc19d660b.html#f20)

Устанавливает ограничение на количество суставов в `joint` в списке суставов костной цепи.

<a id="entry-9558b1a671fcdd"></a>

### `set_joint_limitation_right_axis(index: int, joint: int, direction: int) → void`

[iterate_ik_3d.cpp, строка 286](../source/scene/13923cc19d660b.html#f22)

Аргумент `direction` · Перечисление `SkeletonModifier3D.SecondaryDirection`

Устанавливает ограничение по оси вращения сустава справа в точке `joint` в списке суставов костной цепи.

<a id="entry-08e27bf3d10d4b"></a>

### `set_joint_limitation_right_axis_vector(index: int, joint: int, vector: Vector3) → void`

[iterate_ik_3d.cpp, строка 302](../source/scene/13923cc19d660b.html#f24)

Устанавливает необязательный вектор оси ограничения сустава справа в `joint` в списке суставов костной цепи.

<a id="entry-5a8b2b2b48bab0"></a>

### `set_joint_limitation_rotation_offset(index: int, joint: int, offset: Quaternion) → void`

[iterate_ik_3d.cpp, строка 317](../source/scene/13923cc19d660b.html#f26)

Устанавливает смещение вращения ограничения сустава в `joint` в списке суставов цепочки костей.
Вращение выполняется в локальном пространстве, которое строится по направлению кости (как правило, от родителя к потомку) в качестве оси +Y и `get_joint_limitation_right_axis_vector` в качестве оси +X.
Если оси +X и +Y не ортогональны, ось +X неявно изменяется, чтобы сделать её ортогональной.
Также, если длина `get_joint_limitation_right_axis_vector` равна нулю, пространство создаётся путём вращения эталонной позы с использованием кратчайшей дуги, которая поворачивает ось +Y эталонной позы в соответствии с направлением кости.
В данном случае эталонной позой является поза кости непосредственно перед обработкой обратной кинематики (IK).

<a id="entry-db2daa255b7315"></a>

### `set_joint_rotation_axis(index: int, joint: int, axis: int) → void`

[iterate_ik_3d.cpp, строка 222](../source/scene/13923cc19d660b.html#f15)

Аргумент `axis` · Перечисление `SkeletonModifier3D.RotationAxis`

Устанавливает ось вращения в `joint` в списке суставов цепочки костей.
Оси основаны на пространстве опорной позы; если `axis` равно `SkeletonModifier3D.ROTATION_AXIS_CUSTOM`, вы можете указать любую ось.
Здесь опорной позой является поза кости непосредственно перед обработкой IK.
**Примечание:** Ось вращения и вектор направления вращения не должны быть коллинеарными, чтобы избежать непреднамеренного вращения, поскольку [ChainIK3D](type-ChainIK3D.md) не учитывает силы скручивания.

<a id="entry-956c69fe272c5c"></a>

### `set_joint_rotation_axis_vector(index: int, joint: int, axis_vector: Vector3) → void`

[iterate_ik_3d.cpp, строка 242](../source/scene/13923cc19d660b.html#f17)

Задает вектор оси вращения для указанного сустава в костной цепи.
Этот вектор нормализуется внутренним процессом и представляет ось, вокруг которой может вращаться костная цепь.
Если длина вектора равна `0`, он считается синонимом `SkeletonModifier3D.ROTATION_AXIS_ALL`.

<a id="entry-2cebf836c3ba5b"></a>

### `set_target_node(index: int, target_node: NodePath) → void`

[iterate_ik_3d.cpp, строка 206](../source/scene/13923cc19d660b.html#f13)

Задает целевой узел, до которого пытается добраться конечная кость.

## Свойства

<a id="entry-30391e9964c916"></a>

### `angular_delta_limit`

Тип `float` · Запись `set_angular_delta_limit` · Чтение `get_angular_delta_limit` · По умолчанию `0.034906585`

Максимальное значение, на которое каждая кость может повернуться за одну итерацию.
**Примечание:** Это ограничение применяется на каждой итерации. Например, если `max_iterations` равно `4` и `angular_delta_limit` равно `5` градусам, то максимальное возможное вращение за один кадр составляет `20` градусов.

<a id="entry-a3490796aea82b"></a>

### `deterministic`

Тип `bool` · Запись `set_deterministic` · Чтение `is_deterministic` · По умолчанию `false`

Если `false`, результат вычисляется на основе результата [IterateIK3D](type-IterateIK3D.md) предыдущего кадра в качестве начального состояния.
Если `true`, результат [IterateIK3D](type-IterateIK3D.md) предыдущего кадра отбрасывается. В этот момент новый результат вычисляется на основе положения кости без учета [IterateIK3D](type-IterateIK3D.md) в качестве начального состояния. Это означает, что результат всегда будет равен, пока целевая позиция и предыдущая позиция кости совпадают. Однако, если значения `angular_delta_limit` и `max_iterations` установлены слишком мало, конечная кость цепочки никогда не достигнет цели.

<a id="entry-cc0e2e5860018a"></a>

### `max_iterations`

Тип `int` · Запись `set_max_iterations` · Чтение `get_max_iterations` · По умолчанию `4`

Количество итераций, используемых решателем обратной кинематики для получения более точных результатов.

<a id="entry-4c117609f6a7cc"></a>

### `min_distance`

Тип `float` · Запись `set_min_distance` · Чтение `get_min_distance` · По умолчанию `0.001`

Минимальное расстояние между конечной костью и целью. Если расстояние меньше этого значения, решатель обратной кинематики прекращает дальнейшие итерации.

<a id="entry-f5c856618210e4"></a>

### `setting_count`

Тип `int` · Запись `set_setting_count` · Чтение `get_setting_count` · По умолчанию `0`

Количество настроек.

## Дополнительные методы в дампе Windows

<a id="entry-3f71a90b4ee369"></a>

### `set_max_iterations(max_iterations: int) → void`

[iterate_ik_3d.cpp, строка 172](../source/scene/13923cc19d660b.html#f5)

Записывает значение свойства `max_iterations`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-16c475ae0fc501"></a>

### `get_max_iterations() → int`

[iterate_ik_3d.cpp, строка 176](../source/scene/13923cc19d660b.html#f6)

Возвращает значение свойства `max_iterations`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-41e08b99865159"></a>

### `set_min_distance(min_distance: float) → void`

[iterate_ik_3d.cpp, строка 180](../source/scene/13923cc19d660b.html#f7)

Записывает значение свойства `min_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6ac9f94a25727f"></a>

### `get_min_distance() → float`

[iterate_ik_3d.cpp, строка 184](../source/scene/13923cc19d660b.html#f8)

Возвращает значение свойства `min_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9e4e30e0bbaf34"></a>

### `set_angular_delta_limit(angular_delta_limit: float) → void`

[iterate_ik_3d.cpp, строка 188](../source/scene/13923cc19d660b.html#f9)

Записывает значение свойства `angular_delta_limit`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3a5464cf54873d"></a>

### `get_angular_delta_limit() → float`

[iterate_ik_3d.cpp, строка 192](../source/scene/13923cc19d660b.html#f10)

Возвращает значение свойства `angular_delta_limit`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-20aa1d3ccfd1ab"></a>

### `set_deterministic(deterministic: bool) → void`

[iterate_ik_3d.cpp, строка 196](../source/scene/13923cc19d660b.html#f11)

Записывает значение свойства `deterministic`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d9d5baffe65371"></a>

### `is_deterministic() → bool`

[iterate_ik_3d.cpp, строка 200](../source/scene/13923cc19d660b.html#f12)

Возвращает значение свойства `deterministic`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/iterate_ik_3d.cpp](../source/scene/13923cc19d660b.html)
- [scene/3d/iterate_ik_3d.h](../source/scene/10b3669d318294.html)
