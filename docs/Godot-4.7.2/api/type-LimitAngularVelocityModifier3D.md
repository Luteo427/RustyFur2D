# LimitAngularVelocityModifier3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/LimitAngularVelocityModifier3D.xml)

Ограничить угловую скорость вращения кости.

Этот модификатор ограничивает угловую скорость вращения костей, сравнивая позы между предыдущим и текущим кадрами.
Вы можете добавлять цепочки костей, указывая их корневые и конечные кости, а затем добавлять кости между ними в список. Модификатор обрабатывает либо этот список, либо кости, исключая те, которые находятся в списке, в зависимости от параметра `exclude`.
**Примечание:** Большинство методов в этом классе принимают параметр `index`. Этот параметр указывает, какую запись в списке настроек следует вернуть, если IK имеет несколько записей (например, `settings/<index>/root_bone_name`).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-c01e7827195f84"></a>

### `clear_chains() → void`

[limit_angular_velocity_modifier_3d.cpp, строка 216](../source/scene/517123da8c24dd.html#f15)

Очистить все цепочки.

<a id="entry-de2201b941ae2f"></a>

### `get_end_bone(index: int) → int`

[limit_angular_velocity_modifier_3d.cpp, строка 201](../source/scene/517123da8c24dd.html#f12)

Модификаторы `const`

Возвращает индекс конечной кости цепочки костей.

<a id="entry-1eaaeb910b89d1"></a>

### `get_end_bone_name(index: int) → String`

[limit_angular_velocity_modifier_3d.cpp, строка 178](../source/scene/517123da8c24dd.html#f10)

Модификаторы `const`

Возвращает имя конечной кости цепочки костей.

<a id="entry-88ddd4f1f5d46b"></a>

### `get_root_bone(index: int) → int`

[limit_angular_velocity_modifier_3d.cpp, строка 164](../source/scene/517123da8c24dd.html#f8)

Модификаторы `const`

Возвращает индекс корневой кости цепочки костей.

<a id="entry-bb1b0cfe3d98e6"></a>

### `get_root_bone_name(index: int) → String`

[limit_angular_velocity_modifier_3d.cpp, строка 141](../source/scene/517123da8c24dd.html#f6)

Модификаторы `const`

Возвращает имя корневой кости цепочки костей.

<a id="entry-fdb0b93d8bfbc8"></a>

### `reset() → void`

[limit_angular_velocity_modifier_3d.cpp, строка 432](../source/scene/517123da8c24dd.html#f31)

Устанавливает эталонное положение для сравнения углов относительно текущего положения без учета влияния ограничений. Эта функция автоматически запускается при изменении положения суставов или при активации.

<a id="entry-bb354bdc5cfcbc"></a>

### `set_end_bone(index: int, bone: int) → void`

[limit_angular_velocity_modifier_3d.cpp, строка 183](../source/scene/517123da8c24dd.html#f11)

Устанавливает индекс конечной кости в костной цепи.

<a id="entry-89da4252f4d74a"></a>

### `set_end_bone_name(index: int, bone_name: String) → void`

[limit_angular_velocity_modifier_3d.cpp, строка 169](../source/scene/517123da8c24dd.html#f9)

Задает имя конечной кости цепочки костей.
**Примечание:** Конечная кость должна быть корневой костью или дочерней костью корневой кости.

<a id="entry-4f3dbfab550dad"></a>

### `set_root_bone(index: int, bone: int) → void`

[limit_angular_velocity_modifier_3d.cpp, строка 146](../source/scene/517123da8c24dd.html#f7)

Устанавливает индекс корневой кости цепочки костей.

<a id="entry-4ab092ffa1545c"></a>

### `set_root_bone_name(index: int, bone_name: String) → void`

[limit_angular_velocity_modifier_3d.cpp, строка 132](../source/scene/517123da8c24dd.html#f5)

Задает имя корневой кости цепочки костей.

## Свойства

<a id="entry-0d7468e566a696"></a>

### `chain_count`

Тип `int` · Запись `set_chain_count` · Чтение `get_chain_count` · По умолчанию `0`

Количество цепочек.

<a id="entry-cd8120ae07b8e3"></a>

### `exclude`

Тип `bool` · Запись `set_exclude` · Чтение `is_exclude` · По умолчанию `false`

Если `true`, модификатор обрабатывает кости, не включенные в список костей.
Если `false`, кости, обрабатываемые модификатором, равны костям из списка.

<a id="entry-689e5f3330cc4d"></a>

### `joint_count`

Тип `int` · Чтение `_get_joint_count` · По умолчанию `0`

Количество соединений в списке, созданных динамически цепочками.

<a id="entry-c38c8db6b99907"></a>

### `max_angular_velocity`

Тип `float` · Запись `set_max_angular_velocity` · Чтение `get_max_angular_velocity` · По умолчанию `6.2831855`

Максимальная угловая скорость в секунду.

## Дополнительные методы в дампе Windows

<a id="entry-9fd9af7b852b02"></a>

### `set_chain_count(count: int) → void`

[limit_angular_velocity_modifier_3d.cpp, строка 206](../source/scene/517123da8c24dd.html#f13)

Записывает значение свойства `chain_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4b7904540dcde1"></a>

### `get_chain_count() → int`

[limit_angular_velocity_modifier_3d.cpp, строка 212](../source/scene/517123da8c24dd.html#f14)

Возвращает значение свойства `chain_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4767f11d3d2b49"></a>

### `set_max_angular_velocity(angular_velocity: float) → void`

[limit_angular_velocity_modifier_3d.cpp, строка 234](../source/scene/517123da8c24dd.html#f19)

Записывает значение свойства `max_angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-710cface29b905"></a>

### `get_max_angular_velocity() → float`

[limit_angular_velocity_modifier_3d.cpp, строка 238](../source/scene/517123da8c24dd.html#f20)

Возвращает значение свойства `max_angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f7e2d96a4ddf31"></a>

### `set_exclude(exclude: bool) → void`

[limit_angular_velocity_modifier_3d.cpp, строка 242](../source/scene/517123da8c24dd.html#f21)

Записывает значение свойства `exclude`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-055ec2365fa33c"></a>

### `is_exclude() → bool`

[limit_angular_velocity_modifier_3d.cpp, строка 246](../source/scene/517123da8c24dd.html#f22)

Возвращает значение свойства `exclude`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/limit_angular_velocity_modifier_3d.cpp](../source/scene/517123da8c24dd.html)
