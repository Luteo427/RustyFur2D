# SkeletonModification2DJiggle

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModification2D](type-SkeletonModification2D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SkeletonModification2DJiggle.xml)

Модификация, которая покачивает узлы [Bone2D](type-Bone2D.md) по мере их движения к цели.

Эта модификация перемещает ряд костей, обычно называемых цепочкой костей, к цели. Что делает эту модификацию особенной, так это то, что она вычисляет скорость и ускорение для каждой кости в цепочке костей и запускает очень легкий физический расчет с использованием введенных значений. Это позволяет костям пролетать мимо цели и «покачиваться» вокруг. Ее можно настроить так, чтобы она действовала больше как пружина или покачивалась вокруг, как ткань.
Эта модификация полезна для добавления дополнительного движения таким вещам, как волосы, края одежды и многое другое. Она имеет несколько настроек, которые позволяют контролировать, как сустав движется при движении цели.
**Примечание:** Модификатор Jiggle имеет `jiggle_joints`, которые являются объектами данных, которые содержат данные для каждого сустава в цепочке Jiggle. Это отличается от узлов [Bone2D](type-Bone2D.md)! Соединения Jiggle содержат данные, необходимые для каждого [Bone2D](type-Bone2D.md) в цепочке костей, используемых модификацией Jiggle.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-6effa9a652763e"></a>

### `get_collision_mask() → int`

[skeleton_modification_2d_jiggle.cpp, строка 386](../source/scene/a074733fe1f367.html#f24)

Модификаторы `const`

Возвращает маску столкновений, используемую модификатором Jiggle, когда столкновения включены.

<a id="entry-c25076aa52777f"></a>

### `get_jiggle_joint_bone2d_node(joint_idx: int) → NodePath`

[skeleton_modification_2d_jiggle.cpp, строка 409](../source/scene/a074733fe1f367.html#f28)

Модификаторы `const`

Возвращает узел [Bone2D](type-Bone2D.md), назначенный для сустава Jiggle в `joint_idx`.

<a id="entry-c930c20a7376c0"></a>

### `get_jiggle_joint_bone_index(joint_idx: int) → int`

[skeleton_modification_2d_jiggle.cpp, строка 435](../source/scene/a074733fe1f367.html#f30)

Модификаторы `const`

Возвращает индекс узла [Bone2D](type-Bone2D.md), назначенного для сустава Jiggle в `joint_idx`.

<a id="entry-60198a262daff4"></a>

### `get_jiggle_joint_damping(joint_idx: int) → float`

[skeleton_modification_2d_jiggle.cpp, строка 480](../source/scene/a074733fe1f367.html#f38)

Модификаторы `const`

Возвращает величину демпфирования сочленения Jiggle в `joint_idx`.

<a id="entry-8b04d94dc65369"></a>

### `get_jiggle_joint_gravity(joint_idx: int) → Vector2`

[skeleton_modification_2d_jiggle.cpp, строка 501](../source/scene/a074733fe1f367.html#f42)

Модификаторы `const`

Возвращает [Vector2](type-Vector2.md), представляющий величину силы тяжести, которая влияет на сочленение Jiggle в точке `joint_idx`.

<a id="entry-09809afb6bd70b"></a>

### `get_jiggle_joint_mass(joint_idx: int) → float`

[skeleton_modification_2d_jiggle.cpp, строка 469](../source/scene/a074733fe1f367.html#f36)

Модификаторы `const`

Возвращает массу покачивающегося сочленения в `joint_idx`.

<a id="entry-e6b2166abd99c3"></a>

### `get_jiggle_joint_override(joint_idx: int) → bool`

[skeleton_modification_2d_jiggle.cpp, строка 447](../source/scene/a074733fe1f367.html#f32)

Модификаторы `const`

Возвращает логическое значение, указывающее, переопределяет ли соединение в `joint_idx` данные соединения Jiggle по умолчанию, определенные в модификации.

<a id="entry-cb6b344811a229"></a>

### `get_jiggle_joint_stiffness(joint_idx: int) → float`

[skeleton_modification_2d_jiggle.cpp, строка 458](../source/scene/a074733fe1f367.html#f34)

Модификаторы `const`

Возвращает жесткость шарнирного соединения Jiggle в `joint_idx`.

<a id="entry-f923bd538d219b"></a>

### `get_jiggle_joint_use_gravity(joint_idx: int) → bool`

[skeleton_modification_2d_jiggle.cpp, строка 491](../source/scene/a074733fe1f367.html#f40)

Модификаторы `const`

Возвращает логическое значение, указывающее, использует ли сочленение с параметром `joint_idx` силу тяжести или нет.

<a id="entry-1f3e77335f00df"></a>

### `get_use_colliders() → bool`

[skeleton_modification_2d_jiggle.cpp, строка 378](../source/scene/a074733fe1f367.html#f22)

Модификаторы `const`

Возвращает, учитывает ли модификатор, покачивания физические коллайдеров при решении.

<a id="entry-fdb0b93d8bfbc8"></a>

### `reset() → void`

[skeleton_modification_2d_jiggle.cpp, строка 572](../source/scene/a074733fe1f367.html#f45)

Сбрасывает внутреннее состояние симуляции покачивания к текущим позициям костей, очищая скорость, ускорение и накопленные силы.

<a id="entry-e0e4256707691b"></a>

### `set_collision_mask(collision_mask: int) → void`

[skeleton_modification_2d_jiggle.cpp, строка 382](../source/scene/a074733fe1f367.html#f23)

Устанавливает маску столкновений, которую модификатор Jiggle будет использовать при реагировании на коллайдеры, если модификатор Jiggle настроен на учет коллайдеров.

<a id="entry-a0834d4dd18d72"></a>

### `set_jiggle_joint_bone2d_node(joint_idx: int, bone2d_node: NodePath) → void`

[skeleton_modification_2d_jiggle.cpp, строка 401](../source/scene/a074733fe1f367.html#f27)

Устанавливает узел [Bone2D](type-Bone2D.md), назначенный для сустава Jiggle в `joint_idx`.

<a id="entry-dc20aace5cf49b"></a>

### `set_jiggle_joint_bone_index(joint_idx: int, bone_idx: int) → void`

[skeleton_modification_2d_jiggle.cpp, строка 414](../source/scene/a074733fe1f367.html#f29)

Устанавливает индекс кости, `bone_idx`, для Jiggle joint в `joint_idx`. Когда это возможно, это также обновит `bone2d_node` для Jiggle joint на основе данных, предоставленных связанным скелетом.

<a id="entry-7003323f671f2f"></a>

### `set_jiggle_joint_damping(joint_idx: int, damping: float) → void`

[skeleton_modification_2d_jiggle.cpp, строка 474](../source/scene/a074733fe1f367.html#f37)

Устанавливает величину демпфирования сочленения Jiggle в `joint_idx`.

<a id="entry-d925ec1f30f61b"></a>

### `set_jiggle_joint_gravity(joint_idx: int, gravity: Vector2) → void`

[skeleton_modification_2d_jiggle.cpp, строка 496](../source/scene/a074733fe1f367.html#f41)

Устанавливает вектор силы тяжести сочленения Jiggle на `joint_idx`.

<a id="entry-a5b0299e0386a2"></a>

### `set_jiggle_joint_mass(joint_idx: int, mass: float) → void`

[skeleton_modification_2d_jiggle.cpp, строка 463](../source/scene/a074733fe1f367.html#f35)

Устанавливает массу шарнира Jiggle в `joint_idx`.

<a id="entry-19205ef63f9b4f"></a>

### `set_jiggle_joint_override(joint_idx: int, override: bool) → void`

[skeleton_modification_2d_jiggle.cpp, строка 440](../source/scene/a074733fe1f367.html#f31)

Устанавливает, должен ли Jiggle joint в `joint_idx` переопределять настройки Jiggle joint по умолчанию. Установка этого значения в `true` заставит joint использовать собственные настройки, а не настройки по умолчанию, прикрепленные к модификации.

<a id="entry-e1264a9a74b279"></a>

### `set_jiggle_joint_stiffness(joint_idx: int, stiffness: float) → void`

[skeleton_modification_2d_jiggle.cpp, строка 452](../source/scene/a074733fe1f367.html#f33)

Устанавливает жесткость шарнира Jiggle в `joint_idx`.

<a id="entry-10af2d17b060fd"></a>

### `set_jiggle_joint_use_gravity(joint_idx: int, use_gravity: bool) → void`

[skeleton_modification_2d_jiggle.cpp, строка 485](../source/scene/a074733fe1f367.html#f39)

Устанавливает, будет ли сочленение Jiggle в `joint_idx` использовать гравитацию.

<a id="entry-d3dbcb4bdc2949"></a>

### `set_use_colliders(use_colliders: bool) → void`

[skeleton_modification_2d_jiggle.cpp, строка 373](../source/scene/a074733fe1f367.html#f21)

Если `true`, модификатор Jiggle будет учитывать коллайдеры, не давая им входить в эти объекты столкновения.

## Свойства

<a id="entry-a582966b2a2766"></a>

### `damping`

Тип `float` · Запись `set_damping` · Чтение `get_damping` · По умолчанию `0.75`

Величина демпфирования по умолчанию, применяемая к сочленениям Jiggle, если они не переопределены. Более высокие значения приводят к применению большего количества вычисленной скорости.

<a id="entry-7827a522f9fe40"></a>

### `gravity`

Тип `Vector2` · Запись `set_gravity` · Чтение `get_gravity` · По умолчанию `Vector2(0, 6)`

Значение силы тяжести по умолчанию, применяемое к сочленениям Jiggle, если они не переопределены.

<a id="entry-4a60129455c268"></a>

### `jiggle_data_chain_length`

Тип `int` · Запись `set_jiggle_data_chain_length` · Чтение `get_jiggle_data_chain_length` · По умолчанию `0`

Количество шарнирных соединений в модификации Jiggle.

<a id="entry-6d5014b2825a5f"></a>

### `mass`

Тип `float` · Запись `set_mass` · Чтение `get_mass` · По умолчанию `0.75`

Значение массы по умолчанию, назначенное для сочленений Jiggle, если они не переопределены. Более высокие значения приводят к более быстрым движениям и большему перескоку.

<a id="entry-41d8cd8a6605c1"></a>

### `stiffness`

Тип `float` · Запись `set_stiffness` · Чтение `get_stiffness` · По умолчанию `3.0`

Значение жесткости по умолчанию, назначенное для Jiggle joints, если они не переопределены. Более высокие значения действуют скорее как пружины, быстро перемещаясь в правильное положение.

<a id="entry-b7e05a6f1f80d0"></a>

### `target_nodepath`

Тип `NodePath` · Запись `set_target_node` · Чтение `get_target_node` · По умолчанию `NodePath("")`

NodePath к узлу, который является целью для модификации Jiggle. Это узел, к которому цепь Jiggle будет пытаться повернуть цепочку костей.

<a id="entry-5aac7ab39d0362"></a>

### `use_gravity`

Тип `bool` · Запись `set_use_gravity` · Чтение `get_use_gravity` · По умолчанию `false`

Следует ли применять вектор гравитации `gravity` к шарнирам Jiggle, предполагая, что они не переопределяют настройки по умолчанию.

## Дополнительные методы в дампе Windows

<a id="entry-740171a312fb72"></a>

### `set_target_node(target_nodepath: NodePath) → void`

[skeleton_modification_2d_jiggle.cpp, строка 315](../source/scene/a074733fe1f367.html#f9)

Записывает значение свойства `target_nodepath`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59a457204b4886"></a>

### `get_target_node() → NodePath`

[skeleton_modification_2d_jiggle.cpp, строка 320](../source/scene/a074733fe1f367.html#f10)

Возвращает значение свойства `target_nodepath`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d01efc14d4b298"></a>

### `set_jiggle_data_chain_length(length: int) → void`

[skeleton_modification_2d_jiggle.cpp, строка 395](../source/scene/a074733fe1f367.html#f26)

Записывает значение свойства `jiggle_data_chain_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-54a09f8b188047"></a>

### `get_jiggle_data_chain_length() → int`

[skeleton_modification_2d_jiggle.cpp, строка 391](../source/scene/a074733fe1f367.html#f25)

Возвращает значение свойства `jiggle_data_chain_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cb11f6d5523758"></a>

### `set_stiffness(stiffness: float) → void`

[skeleton_modification_2d_jiggle.cpp, строка 324](../source/scene/a074733fe1f367.html#f11)

Записывает значение свойства `stiffness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1ce7bd2e39245"></a>

### `get_stiffness() → float`

[skeleton_modification_2d_jiggle.cpp, строка 330](../source/scene/a074733fe1f367.html#f12)

Возвращает значение свойства `stiffness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2f6fbe9b01b138"></a>

### `set_mass(mass: float) → void`

[skeleton_modification_2d_jiggle.cpp, строка 334](../source/scene/a074733fe1f367.html#f13)

Записывает значение свойства `mass`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a096c8bea9190e"></a>

### `get_mass() → float`

[skeleton_modification_2d_jiggle.cpp, строка 340](../source/scene/a074733fe1f367.html#f14)

Возвращает значение свойства `mass`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-007daf192d30dc"></a>

### `set_damping(damping: float) → void`

[skeleton_modification_2d_jiggle.cpp, строка 344](../source/scene/a074733fe1f367.html#f15)

Записывает значение свойства `damping`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-42541ecf31497f"></a>

### `get_damping() → float`

[skeleton_modification_2d_jiggle.cpp, строка 351](../source/scene/a074733fe1f367.html#f16)

Возвращает значение свойства `damping`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-860c3ca59a847f"></a>

### `set_use_gravity(use_gravity: bool) → void`

[skeleton_modification_2d_jiggle.cpp, строка 355](../source/scene/a074733fe1f367.html#f17)

Записывает значение свойства `use_gravity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0d71426902a3cd"></a>

### `get_use_gravity() → bool`

[skeleton_modification_2d_jiggle.cpp, строка 360](../source/scene/a074733fe1f367.html#f18)

Возвращает значение свойства `use_gravity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-daac812afacd27"></a>

### `set_gravity(gravity: Vector2) → void`

[skeleton_modification_2d_jiggle.cpp, строка 364](../source/scene/a074733fe1f367.html#f19)

Записывает значение свойства `gravity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e51c2c9cbbe396"></a>

### `get_gravity() → Vector2`

[skeleton_modification_2d_jiggle.cpp, строка 369](../source/scene/a074733fe1f367.html#f20)

Возвращает значение свойства `gravity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/skeleton/skeleton_modification_2d_jiggle.cpp](../source/scene/a074733fe1f367.html)
