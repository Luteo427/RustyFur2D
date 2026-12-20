# TwoBoneIK3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [IKModifier3D](type-IKModifier3D.md) → [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TwoBoneIK3D.xml)

Решатель обратной кинематики на основе вращения при пересечении двух окружностей.

Этот [IKModifier3D](type-IKModifier3D.md) требует наличия целевого полюса. Он обеспечивает детерминированные результаты, строя плоскость из каждого сустава и целевого полюса и находя пересечение двух окружностей (дисков в 3D).
Этот IK может обрабатывать скручивание, задавая направление полюса. Если между каждой заданной костью находится более одной кости, их вращения игнорируются, а прямая линия, соединяющая корневой, средний и средний конечный суставы, рассматривается как виртуальная кость.
**Примечание:** Все методы в этом классе принимают параметр `index`. Этот параметр указывает, какую запись списка настроек возвращать, если IK имеет несколько записей (например, `settings/<index>/root_bone_name`).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-de2201b941ae2f"></a>

### `get_end_bone(index: int) → int`

[two_bone_ik_3d.cpp, строка 322](../source/scene/6a8948c95ce854.html#f16)

Модификаторы `const`

Возвращает индекс конечной кости.

<a id="entry-d91b58c4a349e7"></a>

### `get_end_bone_direction(index: int) → int`

[two_bone_ik_3d.cpp, строка 382](../source/scene/6a8948c95ce854.html#f22)

Модификаторы `const`

Перечисление результата `SkeletonModifier3D.BoneDirection`

Возвращает направление хвоста конечной кости, когда `is_end_bone_extended` имеет значение `true`.

<a id="entry-e077c7a09bda75"></a>

### `get_end_bone_length(index: int) → float`

[two_bone_ik_3d.cpp, строка 400](../source/scene/6a8948c95ce854.html#f24)

Модификаторы `const`

Возвращает длину хвостовой части конечной кости цепочки костей, когда `is_end_bone_extended` имеет значение `true`.

<a id="entry-1eaaeb910b89d1"></a>

### `get_end_bone_name(index: int) → String`

[two_bone_ik_3d.cpp, строка 298](../source/scene/6a8948c95ce854.html#f14)

Модификаторы `const`

Возвращает название конечной кости.

<a id="entry-1e61ea6f48c0f6"></a>

### `get_middle_bone(index: int) → int`

[two_bone_ik_3d.cpp, строка 284](../source/scene/6a8948c95ce854.html#f12)

Модификаторы `const`

Возвращает индекс средней кости.

<a id="entry-8cf0399024b4b2"></a>

### `get_middle_bone_name(index: int) → String`

[two_bone_ik_3d.cpp, строка 259](../source/scene/6a8948c95ce854.html#f10)

Модификаторы `const`

Возвращает название средней кости.

<a id="entry-92fb56f6de4274"></a>

### `get_pole_direction(index: int) → int`

[two_bone_ik_3d.cpp, строка 447](../source/scene/6a8948c95ce854.html#f30)

Модификаторы `const`

Перечисление результата `SkeletonModifier3D.SecondaryDirection`

Возвращает направление полюса.

<a id="entry-a7ba7b4274daf1"></a>

### `get_pole_direction_vector(index: int) → Vector3`

[two_bone_ik_3d.cpp, строка 468](../source/scene/6a8948c95ce854.html#f32)

Модификаторы `const`

Возвращает вектор направления полюса.
Если `get_pole_direction` равен `SkeletonModifier3D.SECONDARY_DIRECTION_NONE`, этот метод возвращает `Vector3(0, 0, 0)`.

<a id="entry-09b1deecebf414"></a>

### `get_pole_node(index: int) → NodePath`

[two_bone_ik_3d.cpp, строка 428](../source/scene/6a8948c95ce854.html#f28)

Модификаторы `const`

Возвращает целевой узел столба, который строит плоскость, на которой находятся все шарниры и которую столб пытается направить.

<a id="entry-88ddd4f1f5d46b"></a>

### `get_root_bone(index: int) → int`

[two_bone_ik_3d.cpp, строка 245](../source/scene/6a8948c95ce854.html#f8)

Модификаторы `const`

Возвращает индекс корневой кости.

<a id="entry-bb1b0cfe3d98e6"></a>

### `get_root_bone_name(index: int) → String`

[two_bone_ik_3d.cpp, строка 222](../source/scene/6a8948c95ce854.html#f6)

Модификаторы `const`

Возвращает имя корневой кости.

<a id="entry-cafb9ef161a13a"></a>

### `get_target_node(index: int) → NodePath`

[two_bone_ik_3d.cpp, строка 414](../source/scene/6a8948c95ce854.html#f26)

Модификаторы `const`

Возвращает целевой узел, до которого пытается добраться конечная кость.

<a id="entry-cdeef7bd35e323"></a>

### `is_end_bone_extended(index: int) → bool`

[two_bone_ik_3d.cpp, строка 361](../source/scene/6a8948c95ce854.html#f20)

Модификаторы `const`

Возвращает `true`, если конечная кость удлинена и имеет хвост.

<a id="entry-467bb72e6e1df6"></a>

### `is_using_virtual_end(index: int) → bool`

[two_bone_ik_3d.cpp, строка 342](../source/scene/6a8948c95ce854.html#f18)

Модификаторы `const`

Возвращает `true`, если конечная кость является продолжением средней кости в качестве виртуальной кости.

<a id="entry-bb354bdc5cfcbc"></a>

### `set_end_bone(index: int, bone: int) → void`

[two_bone_ik_3d.cpp, строка 303](../source/scene/6a8948c95ce854.html#f15)

Устанавливает индекс конечной кости.

<a id="entry-8597758c03e200"></a>

### `set_end_bone_direction(index: int, bone_direction: int) → void`

[two_bone_ik_3d.cpp, строка 366](../source/scene/6a8948c95ce854.html#f21)

Аргумент `bone_direction` · Перечисление `SkeletonModifier3D.BoneDirection`

Задает направление хвостовой части конечной кости, когда `is_end_bone_extended` имеет значение `true`.

<a id="entry-3810e8096534a4"></a>

### `set_end_bone_length(index: int, length: float) → void`

[two_bone_ik_3d.cpp, строка 387](../source/scene/6a8948c95ce854.html#f23)

Устанавливает длину хвостовой части конечной кости, когда `is_end_bone_extended` имеет значение `true`.

<a id="entry-89da4252f4d74a"></a>

### `set_end_bone_name(index: int, bone_name: String) → void`

[two_bone_ik_3d.cpp, строка 289](../source/scene/6a8948c95ce854.html#f13)

Задает имя конечной кости.
**Примечание:** Конечная кость должна быть дочерней по отношению к средней кости.

<a id="entry-282e6844eb0353"></a>

### `set_extend_end_bone(index: int, enabled: bool) → void`

[two_bone_ik_3d.cpp, строка 347](../source/scene/6a8948c95ce854.html#f19)

Если `enabled` равно `true`, конечная кость удлиняется, образуя хвост.

<a id="entry-7df6ed184f5c07"></a>

### `set_middle_bone(index: int, bone: int) → void`

[two_bone_ik_3d.cpp, строка 264](../source/scene/6a8948c95ce854.html#f11)

Устанавливает средний индекс кости.

<a id="entry-2c4cf58c8b10a0"></a>

### `set_middle_bone_name(index: int, bone_name: String) → void`

[two_bone_ik_3d.cpp, строка 250](../source/scene/6a8948c95ce854.html#f9)

Задает имя средней кости.
**Примечание:** Средняя кость должна быть дочерней по отношению к корневой кости.

<a id="entry-0bd4b9114f7e3a"></a>

### `set_pole_direction(index: int, direction: int) → void`

[two_bone_ik_3d.cpp, строка 433](../source/scene/6a8948c95ce854.html#f29)

Аргумент `direction` · Перечисление `SkeletonModifier3D.SecondaryDirection`

Задает направление полюса.
Полюс расположен на средней кости и будет направлен к целевой точке.
Ось вращения — это вектор, ортогональный этому вектору и вектору прямого вращения.
**Примечание:** Направление полюса и вектор прямого вращения не должны быть коллинеарными, чтобы избежать непреднамеренного вращения.

<a id="entry-6531e22cfb58a9"></a>

### `set_pole_direction_vector(index: int, vector: Vector3) → void`

[two_bone_ik_3d.cpp, строка 452](../source/scene/6a8948c95ce854.html#f31)

Задает вектор направления полюса.
Этот вектор нормализуется внутренним процессом.
Если длина вектора равна `0`, он считается синонимом `SkeletonModifier3D.SECONDARY_DIRECTION_NONE`.

<a id="entry-4402ead184471e"></a>

### `set_pole_node(index: int, pole_node: NodePath) → void`

[two_bone_ik_3d.cpp, строка 419](../source/scene/6a8948c95ce854.html#f27)

Задает целевой узел столба, который строит плоскость, на которой находятся все соединения и которую столб пытается направить.

<a id="entry-4f3dbfab550dad"></a>

### `set_root_bone(index: int, bone: int) → void`

[two_bone_ik_3d.cpp, строка 227](../source/scene/6a8948c95ce854.html#f7)

Устанавливает индекс корневой кости.

<a id="entry-4ab092ffa1545c"></a>

### `set_root_bone_name(index: int, bone_name: String) → void`

[two_bone_ik_3d.cpp, строка 213](../source/scene/6a8948c95ce854.html#f5)

Задает имя корневой кости.

<a id="entry-2cebf836c3ba5b"></a>

### `set_target_node(index: int, target_node: NodePath) → void`

[two_bone_ik_3d.cpp, строка 405](../source/scene/6a8948c95ce854.html#f25)

Задает целевой узел, до которого пытается добраться конечная кость.

<a id="entry-6f4c4a6d3ba10c"></a>

### `set_use_virtual_end(index: int, enabled: bool) → void`

[two_bone_ik_3d.cpp, строка 327](../source/scene/6a8948c95ce854.html#f17)

Если `enabled` равно `true`, конечная кость отходит от средней кости как виртуальная кость.

## Свойства

<a id="entry-f5c856618210e4"></a>

### `setting_count`

Тип `int` · Запись `set_setting_count` · Чтение `get_setting_count` · По умолчанию `0`

Количество настроек.

## Реализация в исходниках

- [scene/3d/two_bone_ik_3d.cpp](../source/scene/6a8948c95ce854.html)
- [scene/3d/two_bone_ik_3d.h](../source/scene/e1982f4d76f846.html)
