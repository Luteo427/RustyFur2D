# SpringBoneSimulator3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SpringBoneSimulator3D.xml)

[SkeletonModifier3D](type-SkeletonModifier3D.md) для применения инерционных колебаний к цепям костей.

Этот [SkeletonModifier3D](type-SkeletonModifier3D.md) можно использовать для покачивания волос, ткани и хвостов. Этот модификатор ведет себя иначе, чем [PhysicalBoneSimulator3D](type-PhysicalBoneSimulator3D.md), поскольку он пытается вернуть исходную позу после модификации.
Если вы настроите `set_root_bone` и `set_end_bone`, он будет рассматриваться как одна цепочка костей. Обратите внимание, что он не поддерживает разветвленную цепь, например, Y-образные цепи.
Когда создается цепочка костей, из костей, которые находятся между ними и перечислены в списке суставов, генерируется массив.
К каждому суставу можно применить несколько свойств, например `set_joint_stiffness`, `set_joint_drag` и `set_joint_gravity`.
Для простоты вы можете задать значения для всех суставов одновременно с помощью [Curve](type-Curve.md). Если вы хотите указать подробные значения по отдельности, установите `set_individual_config` на `true`.
Для физического моделирования [SpringBoneSimulator3D](type-SpringBoneSimulator3D.md) может иметь дочерние элементы для самостоятельного столкновения, не связанным с [PhysicsServer3D](type-PhysicsServer3D.md), см. также [SpringBoneCollision3D](type-SpringBoneCollision3D.md).
**Предупреждение:** Масштабированный [SpringBoneSimulator3D](type-SpringBoneSimulator3D.md) скорее всего не будет вести себя так, как ожидается. Убедитесь, что родительский [Skeleton3D](type-Skeleton3D.md) и его кости не масштабированы.
**Примечание:** Большинство методов в этом классе принимают параметр `index`. Этот параметр указывает, какую запись списка настроек возвращать, если IK имеет несколько записей (например, `settings/<index>/root_bone_name`).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-c14e3f7344b14d"></a>

### `are_all_child_collisions_enabled(index: int) → bool`

[spring_bone_simulator_3d.cpp, строка 1093](../source/scene/e33815f4a32b24.html#f75)

Модификаторы `const`

Возвращает `true`, если все дочерние [SpringBoneCollision3D](type-SpringBoneCollision3D.md) содержатся в списке столкновений по адресу `index` в настройках.

<a id="entry-f5446f431ec4ab"></a>

### `clear_collisions(index: int) → void`

[spring_bone_simulator_3d.cpp, строка 1202](../source/scene/e33815f4a32b24.html#f85)

Удаляет все столкновения из списка столкновений по адресу `index` в настройках, когда `are_all_child_collisions_enabled` имеет значение `false`.

<a id="entry-1d0405744ecb89"></a>

### `clear_exclude_collisions(index: int) → void`

[spring_bone_simulator_3d.cpp, строка 1146](../source/scene/e33815f4a32b24.html#f80)

Удаляет все исключенные столкновения из списка столкновений по адресу `index` в настройках, когда `are_all_child_collisions_enabled` имеет значение `true`.

<a id="entry-8a549f5b4e9f82"></a>

### `clear_settings() → void`

[spring_bone_simulator_3d.cpp, строка 870](../source/scene/e33815f4a32b24.html#f52)

Очищает все настройки.

<a id="entry-ef16d4e63da946"></a>

### `get_center_bone(index: int) → int`

[spring_bone_simulator_3d.cpp, строка 643](../source/scene/e33815f4a32b24.html#f27)

Модификаторы `const`

Возвращает индекс центральной кости цепочки костей.

<a id="entry-f957033431d323"></a>

### `get_center_bone_name(index: int) → String`

[spring_bone_simulator_3d.cpp, строка 620](../source/scene/e33815f4a32b24.html#f25)

Модификаторы `const`

Возвращает имя центральной кости цепочки костей.

<a id="entry-c837f23013daf4"></a>

### `get_center_from(index: int) → int`

[spring_bone_simulator_3d.cpp, строка 589](../source/scene/e33815f4a32b24.html#f21)

Модификаторы `const`

Перечисление результата `SpringBoneSimulator3D.CenterFrom`

Возвращает, откуда берёт начало центр в костной цепи.

<a id="entry-b579d07c65172b"></a>

### `get_center_node(index: int) → NodePath`

[spring_bone_simulator_3d.cpp, строка 606](../source/scene/e33815f4a32b24.html#f23)

Модификаторы `const`

Возвращает путь центрального узла цепочки костей.

<a id="entry-ee4c5c7298eaea"></a>

### `get_collision_count(index: int) → int`

[spring_bone_simulator_3d.cpp, строка 1196](../source/scene/e33815f4a32b24.html#f84)

Модификаторы `const`

Возвращает количество столкновений в списке столкновений цепочки костей, когда `are_all_child_collisions_enabled` равен `false`.

<a id="entry-cc119057917a50"></a>

### `get_collision_path(index: int, collision: int) → NodePath`

[spring_bone_simulator_3d.cpp, строка 1178](../source/scene/e33815f4a32b24.html#f82)

Модификаторы `const`

Возвращает путь к узлу [SpringBoneCollision3D](type-SpringBoneCollision3D.md) в `collision` в списке столкновений цепочки костей, когда `are_all_child_collisions_enabled` имеет значение `false`.

<a id="entry-d3dc96c938f2da"></a>

### `get_drag(index: int) → float`

[spring_bone_simulator_3d.cpp, строка 725](../source/scene/e33815f4a32b24.html#f37)

Модификаторы `const`

Возвращает кривую затухания силы сопротивления цепи костей.

<a id="entry-b90ca3749bbbf6"></a>

### `get_drag_damping_curve(index: int) → Curve`

[spring_bone_simulator_3d.cpp, строка 745](../source/scene/e33815f4a32b24.html#f39)

Модификаторы `const`

Возвращает кривую затухания силы сопротивления цепи костей.

<a id="entry-de2201b941ae2f"></a>

### `get_end_bone(index: int) → int`

[spring_bone_simulator_3d.cpp, строка 513](../source/scene/e33815f4a32b24.html#f12)

Модификаторы `const`

Возвращает индекс конечной кости цепочки костей.

<a id="entry-d91b58c4a349e7"></a>

### `get_end_bone_direction(index: int) → int`

[spring_bone_simulator_3d.cpp, строка 542](../source/scene/e33815f4a32b24.html#f16)

Модификаторы `const`

Перечисление результата `SkeletonModifier3D.BoneDirection`

Возвращает направление хвоста конечной кости цепочки костей, когда `is_end_bone_extended` имеет значение `true`.

<a id="entry-e077c7a09bda75"></a>

### `get_end_bone_length(index: int) → float`

[spring_bone_simulator_3d.cpp, строка 560](../source/scene/e33815f4a32b24.html#f18)

Модификаторы `const`

Возвращает длину хвостовой части конечной кости цепочки костей, когда `is_end_bone_extended` имеет значение `true`.

<a id="entry-1eaaeb910b89d1"></a>

### `get_end_bone_name(index: int) → String`

[spring_bone_simulator_3d.cpp, строка 489](../source/scene/e33815f4a32b24.html#f10)

Модификаторы `const`

Возвращает имя конечной кости цепочки костей.

<a id="entry-a5d9839cec3f72"></a>

### `get_exclude_collision_count(index: int) → int`

[spring_bone_simulator_3d.cpp, строка 1140](../source/scene/e33815f4a32b24.html#f79)

Модификаторы `const`

Возвращает количество исключенных столкновений из списка исключенных столкновений цепочки костей, когда `are_all_child_collisions_enabled` имеет значение `true`.

<a id="entry-a6eeacde611400"></a>

### `get_exclude_collision_path(index: int, collision: int) → NodePath`

[spring_bone_simulator_3d.cpp, строка 1122](../source/scene/e33815f4a32b24.html#f77)

Модификаторы `const`

Возвращает путь к узлу [SpringBoneCollision3D](type-SpringBoneCollision3D.md) в `collision` в списке исключений столкновений цепочки костей, когда `are_all_child_collisions_enabled` имеет значение `true`.

<a id="entry-ea6224fa47542c"></a>

### `get_gravity(index: int) → float`

[spring_bone_simulator_3d.cpp, строка 759](../source/scene/e33815f4a32b24.html#f41)

Модификаторы `const`

Возвращает величину гравитации костной цепи.

<a id="entry-fc47b4780f87fc"></a>

### `get_gravity_damping_curve(index: int) → Curve`

[spring_bone_simulator_3d.cpp, строка 779](../source/scene/e33815f4a32b24.html#f43)

Модификаторы `const`

Возвращает кривую затухания величины гравитации костной цепи.

<a id="entry-d215aa09c7d8d4"></a>

### `get_gravity_direction(index: int) → Vector3`

[spring_bone_simulator_3d.cpp, строка 794](../source/scene/e33815f4a32b24.html#f45)

Модификаторы `const`

Возвращает направление гравитации костной цепи.

<a id="entry-28bfd8ddf42dbf"></a>

### `get_joint_bone(index: int, joint: int) → int`

[spring_bone_simulator_3d.cpp, строка 911](../source/scene/e33815f4a32b24.html#f57)

Модификаторы `const`

Возвращает индекс кости в `joint` в списке суставов цепочки костей.

<a id="entry-46d6dce4c18db7"></a>

### `get_joint_bone_name(index: int, joint: int) → String`

[spring_bone_simulator_3d.cpp, строка 888](../source/scene/e33815f4a32b24.html#f55)

Модификаторы `const`

Возвращает имя кости в `joint` в списке суставов цепочки костей.

<a id="entry-eadaa3689c8d15"></a>

### `get_joint_count(index: int) → int`

[spring_bone_simulator_3d.cpp, строка 1079](../source/scene/e33815f4a32b24.html#f73)

Модификаторы `const`

Возвращает количество суставов в списке суставов цепочки костей.

<a id="entry-e5fafa18dfba10"></a>

### `get_joint_drag(index: int, joint: int) → float`

[spring_bone_simulator_3d.cpp, строка 965](../source/scene/e33815f4a32b24.html#f63)

Модификаторы `const`

Возвращает силу сопротивления в `joint` в списке суставов цепочки костей.

<a id="entry-dfaa540143af7a"></a>

### `get_joint_gravity(index: int, joint: int) → float`

[spring_bone_simulator_3d.cpp, строка 982](../source/scene/e33815f4a32b24.html#f65)

Модификаторы `const`

Возвращает величину гравитации в точке `joint` в списке суставов цепи костей.

<a id="entry-de805e58cbc62e"></a>

### `get_joint_gravity_direction(index: int, joint: int) → Vector3`

[spring_bone_simulator_3d.cpp, строка 1000](../source/scene/e33815f4a32b24.html#f67)

Модификаторы `const`

Возвращает направление гравитации в точке `joint` в списке суставов цепочки костей.

<a id="entry-a182e11b66ef3d"></a>

### `get_joint_radius(index: int, joint: int) → float`

[spring_bone_simulator_3d.cpp, строка 931](../source/scene/e33815f4a32b24.html#f59)

Модификаторы `const`

Возвращает радиус в точке `joint` в списке суставов цепочки костей.

<a id="entry-67c3a323bc3178"></a>

### `get_joint_rotation_axis(index: int, joint: int) → int`

[spring_bone_simulator_3d.cpp, строка 1026](../source/scene/e33815f4a32b24.html#f69)

Модификаторы `const`

Перечисление результата `SkeletonModifier3D.RotationAxis`

Возвращает ось вращения в `joint` в списке суставов цепочки костей.

<a id="entry-d07b4aa8e2e35d"></a>

### `get_joint_rotation_axis_vector(index: int, joint: int) → Vector3`

[spring_bone_simulator_3d.cpp, строка 1051](../source/scene/e33815f4a32b24.html#f71)

Модификаторы `const`

Возвращает вектор оси вращения для указанного сустава в костной цепи. Этот вектор представляет ось, вокруг которой может вращаться сустав. Он определяется на основе оси вращения, заданной для сустава.
Если `get_joint_rotation_axis` равен `SkeletonModifier3D.ROTATION_AXIS_ALL`, этот метод возвращает `Vector3(0, 0, 0)`.

<a id="entry-8e8d9d5a114b11"></a>

### `get_joint_stiffness(index: int, joint: int) → float`

[spring_bone_simulator_3d.cpp, строка 948](../source/scene/e33815f4a32b24.html#f61)

Модификаторы `const`

Возвращает силу жесткости в `joint` в списке суставов цепи костей.

<a id="entry-842be0b739d210"></a>

### `get_radius(index: int) → float`

[spring_bone_simulator_3d.cpp, строка 657](../source/scene/e33815f4a32b24.html#f29)

Модификаторы `const`

Возвращает радиус сустава костной цепи.

<a id="entry-a27580cd47764d"></a>

### `get_radius_damping_curve(index: int) → Curve`

[spring_bone_simulator_3d.cpp, строка 677](../source/scene/e33815f4a32b24.html#f31)

Модификаторы `const`

Возвращает кривую демпфирования радиуса сустава цепи костей.

<a id="entry-88ddd4f1f5d46b"></a>

### `get_root_bone(index: int) → int`

[spring_bone_simulator_3d.cpp, строка 475](../source/scene/e33815f4a32b24.html#f8)

Модификаторы `const`

Возвращает индекс корневой кости цепочки костей.

<a id="entry-bb1b0cfe3d98e6"></a>

### `get_root_bone_name(index: int) → String`

[spring_bone_simulator_3d.cpp, строка 452](../source/scene/e33815f4a32b24.html#f6)

Модификаторы `const`

Возвращает имя корневой кости цепочки костей.

<a id="entry-9a9adfc8dcf14a"></a>

### `get_rotation_axis(index: int) → int`

[spring_bone_simulator_3d.cpp, строка 809](../source/scene/e33815f4a32b24.html#f47)

Модификаторы `const`

Перечисление результата `SkeletonModifier3D.RotationAxis`

Возвращает ось вращения цепи костей.

<a id="entry-9dd1c486ebba1b"></a>

### `get_rotation_axis_vector(index: int) → Vector3`

[spring_bone_simulator_3d.cpp, строка 823](../source/scene/e33815f4a32b24.html#f49)

Модификаторы `const`

Возвращает вектор оси вращения цепочки костей. Этот вектор представляет ось, вокруг которой может вращаться цепочка костей. Он определяется на основе оси вращения, заданной для цепочки костей.
Если `get_rotation_axis` равен `SkeletonModifier3D.ROTATION_AXIS_ALL`, этот метод возвращает `Vector3(0, 0, 0)`.

<a id="entry-c0f892db467ee8"></a>

### `get_stiffness(index: int) → float`

[spring_bone_simulator_3d.cpp, строка 691](../source/scene/e33815f4a32b24.html#f33)

Модификаторы `const`

Возвращает силу жесткости костной цепи.

<a id="entry-041ddeb0f849d9"></a>

### `get_stiffness_damping_curve(index: int) → Curve`

[spring_bone_simulator_3d.cpp, строка 711](../source/scene/e33815f4a32b24.html#f35)

Модификаторы `const`

Возвращает кривую демпфирования силы жесткости костной цепи.

<a id="entry-6c745e3cab2a7e"></a>

### `is_config_individual(index: int) → bool`

[spring_bone_simulator_3d.cpp, строка 883](../source/scene/e33815f4a32b24.html#f54)

Модификаторы `const`

Возвращает `true`, если конфигурацию можно редактировать индивидуально для каждого сочленения.

<a id="entry-cdeef7bd35e323"></a>

### `is_end_bone_extended(index: int) → bool`

[spring_bone_simulator_3d.cpp, строка 525](../source/scene/e33815f4a32b24.html#f14)

Модификаторы `const`

Возвращает `true`, если конечная кость удлинена и имеет хвост.

<a id="entry-fdb0b93d8bfbc8"></a>

### `reset() → void`

[spring_bone_simulator_3d.cpp, строка 1736](../source/scene/e33815f4a32b24.html#f112)

Сбрасывает состояние симуляции относительно текущей позы кости.
Полезно для предотвращения резкого изменения результата симуляции. Например, вызов этого метода сразу после вызова `AnimationPlayer.play` без затухания или в предыдущем сигнале `SkeletonModifier3D.modification_processed`, если его состояние существенно изменилось.

<a id="entry-20ed7aad084a4d"></a>

### `set_center_bone(index: int, bone: int) → void`

[spring_bone_simulator_3d.cpp, строка 625](../source/scene/e33815f4a32b24.html#f26)

Устанавливает индекс центральной кости в костной цепи.

<a id="entry-e92023aec0e09e"></a>

### `set_center_bone_name(index: int, bone_name: String) → void`

[spring_bone_simulator_3d.cpp, строка 611](../source/scene/e33815f4a32b24.html#f24)

Задает имя центральной кости в цепочке костей.

<a id="entry-d62ce73daeb7ad"></a>

### `set_center_from(index: int, center_from: int) → void`

[spring_bone_simulator_3d.cpp, строка 579](../source/scene/e33815f4a32b24.html#f20)

Аргумент `center_from` · Перечисление `SpringBoneSimulator3D.CenterFrom`

Устанавливает, откуда в цепочке костей берется центр.
Движение костей рассчитывается на основе разницы в относительном расстоянии между центром и костью в предыдущем и следующем кадрах.
Например, если родительский [Skeleton3D](type-Skeleton3D.md) используется в качестве центра, кости считаются не перемещенными, если [Skeleton3D](type-Skeleton3D.md) перемещается в мире.
В этом случае только изменение позы кости считается перемещением кости.

<a id="entry-fcf10a865f9fec"></a>

### `set_center_node(index: int, node_path: NodePath) → void`

[spring_bone_simulator_3d.cpp, строка 594](../source/scene/e33815f4a32b24.html#f22)

Устанавливает путь центрального узла цепочки костей.

<a id="entry-65603e7a9bb18e"></a>

### `set_collision_count(index: int, count: int) → void`

[spring_bone_simulator_3d.cpp, строка 1185](../source/scene/e33815f4a32b24.html#f83)

Устанавливает количество столкновений в списке столкновений в `index` в настройках, когда `are_all_child_collisions_enabled` имеет значение `false`.

<a id="entry-cf0d07e1fa9cc4"></a>

### `set_collision_path(index: int, collision: int, node_path: NodePath) → void`

[spring_bone_simulator_3d.cpp, строка 1154](../source/scene/e33815f4a32b24.html#f81)

Устанавливает путь узла [SpringBoneCollision3D](type-SpringBoneCollision3D.md) в `collision` в списке столкновений цепочки костей, когда `are_all_child_collisions_enabled` имеет значение `false`.

<a id="entry-7dc203c5cefaa4"></a>

### `set_drag(index: int, drag: float) → void`

[spring_bone_simulator_3d.cpp, строка 716](../source/scene/e33815f4a32b24.html#f36)

Устанавливает силу сопротивления цепи костей. Чем больше значение, тем сильнее подавляется покачивание.
Значение масштабируется `set_drag_damping_curve` и кэшируется в каждой настройке сустава в списке суставов.

<a id="entry-bc0c93556e54c7"></a>

### `set_drag_damping_curve(index: int, curve: Curve) → void`

[spring_bone_simulator_3d.cpp, строка 730](../source/scene/e33815f4a32b24.html#f38)

Устанавливает кривую затухания силы сопротивления цепи костей.

<a id="entry-38484ce38fa695"></a>

### `set_enable_all_child_collisions(index: int, enabled: bool) → void`

[spring_bone_simulator_3d.cpp, строка 1087](../source/scene/e33815f4a32b24.html#f74)

Если `enabled` имеет значение `true`, все дочерние [SpringBoneCollision3D](type-SpringBoneCollision3D.md) сталкиваются, а `set_exclude_collision_path` включен как список исключений в `index` в настройках.
Если `enabled` имеет значение `false`, вам необходимо вручную зарегистрировать все допустимые столкновения с помощью `set_collision_path`.

<a id="entry-bb354bdc5cfcbc"></a>

### `set_end_bone(index: int, bone: int) → void`

[spring_bone_simulator_3d.cpp, строка 494](../source/scene/e33815f4a32b24.html#f11)

Устанавливает индекс конечной кости в костной цепи.

<a id="entry-8597758c03e200"></a>

### `set_end_bone_direction(index: int, bone_direction: int) → void`

[spring_bone_simulator_3d.cpp, строка 530](../source/scene/e33815f4a32b24.html#f15)

Аргумент `bone_direction` · Перечисление `SkeletonModifier3D.BoneDirection`

Устанавливает направление хвоста конечной кости цепочки костей, когда `is_end_bone_extended` имеет значение `true`.

<a id="entry-3810e8096534a4"></a>

### `set_end_bone_length(index: int, length: float) → void`

[spring_bone_simulator_3d.cpp, строка 547](../source/scene/e33815f4a32b24.html#f17)

Устанавливает длину конечной кости цепи костей, когда `is_end_bone_extended` имеет значение `true`.

<a id="entry-89da4252f4d74a"></a>

### `set_end_bone_name(index: int, bone_name: String) → void`

[spring_bone_simulator_3d.cpp, строка 480](../source/scene/e33815f4a32b24.html#f9)

Задает имя конечной кости цепочки костей.
**Примечание:** Конечная кость должна быть корневой костью или дочерней костью корневой кости. Если они одинаковы, хвост должен быть расширен `set_extend_end_bone`, чтобы покачивать кость.

<a id="entry-6d84e7ae5ef5c1"></a>

### `set_exclude_collision_count(index: int, count: int) → void`

[spring_bone_simulator_3d.cpp, строка 1129](../source/scene/e33815f4a32b24.html#f78)

Устанавливает количество исключаемых столкновений в списке исключаемых столкновений в `index` в настройках, когда `are_all_child_collisions_enabled` имеет значение `true`.

<a id="entry-e7025808669cac"></a>

### `set_exclude_collision_path(index: int, collision: int, node_path: NodePath) → void`

[spring_bone_simulator_3d.cpp, строка 1098](../source/scene/e33815f4a32b24.html#f76)

Устанавливает путь узла [SpringBoneCollision3D](type-SpringBoneCollision3D.md) в `collision` в списке исключений столкновений цепочки костей, когда `are_all_child_collisions_enabled` имеет значение `true`.

<a id="entry-282e6844eb0353"></a>

### `set_extend_end_bone(index: int, enabled: bool) → void`

[spring_bone_simulator_3d.cpp, строка 518](../source/scene/e33815f4a32b24.html#f13)

Если `enabled` равно `true`, конечная кость удлиняется, образуя хвост.
Конфигурация расширенного хвоста назначается последнему элементу в списке суставов. Другими словами, если вы установите `enabled` в `false`, конфигурация последнего элемента в списке суставов не повлияет на результат моделирования.

<a id="entry-a124555760ce7b"></a>

### `set_gravity(index: int, gravity: float) → void`

[spring_bone_simulator_3d.cpp, строка 750](../source/scene/e33815f4a32b24.html#f40)

Устанавливает величину гравитации цепи костей. Это значение не является ускорением, а постоянной скоростью движения в `set_gravity_direction`.
Если `gravity` не равен `0`, измененная поза не вернется к исходной позе, поскольку на нее всегда влияет гравитация.
Значение масштабируется `set_gravity_damping_curve` и кэшируется в каждой настройке сочленения в списке сочленений.

<a id="entry-8202f7298f60f3"></a>

### `set_gravity_damping_curve(index: int, curve: Curve) → void`

[spring_bone_simulator_3d.cpp, строка 764](../source/scene/e33815f4a32b24.html#f42)

Устанавливает кривую затухания величины гравитации костной цепи.

<a id="entry-0a6b0b6b6b5c4d"></a>

### `set_gravity_direction(index: int, gravity_direction: Vector3) → void`

[spring_bone_simulator_3d.cpp, строка 784](../source/scene/e33815f4a32b24.html#f44)

Устанавливает направление гравитации цепи костей. Это значение внутренне нормализуется, а затем умножается на `set_gravity`.
Значение кэшируется в каждой настройке сустава в списке суставов.

<a id="entry-fa7e23ba2f5637"></a>

### `set_individual_config(index: int, enabled: bool) → void`

[spring_bone_simulator_3d.cpp, строка 876](../source/scene/e33815f4a32b24.html#f53)

Если `enabled` имеет значение `true`, конфигурацию можно редактировать индивидуально для каждого соединения.

<a id="entry-34fe581d81887f"></a>

### `set_joint_drag(index: int, joint: int, drag: float) → void`

[spring_bone_simulator_3d.cpp, строка 955](../source/scene/e33815f4a32b24.html#f62)

Устанавливает силу сопротивления в `joint` в списке суставов цепочки костей, когда `is_config_individual` имеет значение `true`.

<a id="entry-b207ec1d8e95aa"></a>

### `set_joint_gravity(index: int, joint: int, gravity: float) → void`

[spring_bone_simulator_3d.cpp, строка 972](../source/scene/e33815f4a32b24.html#f64)

Устанавливает величину гравитации в `joint` в списке суставов цепочки костей, когда `is_config_individual` имеет значение `true`.

<a id="entry-d70843221a2431"></a>

### `set_joint_gravity_direction(index: int, joint: int, gravity_direction: Vector3) → void`

[spring_bone_simulator_3d.cpp, строка 989](../source/scene/e33815f4a32b24.html#f66)

Устанавливает направление гравитации в `joint` в списке суставов цепочки костей, когда `is_config_individual` имеет значение `true`.

<a id="entry-c252082b6d35fb"></a>

### `set_joint_radius(index: int, joint: int, radius: float) → void`

[spring_bone_simulator_3d.cpp, строка 918](../source/scene/e33815f4a32b24.html#f58)

Устанавливает радиус сустава в `joint` в списке суставов цепочки костей, когда `is_config_individual` имеет значение `true`.

<a id="entry-db2daa255b7315"></a>

### `set_joint_rotation_axis(index: int, joint: int, axis: int) → void`

[spring_bone_simulator_3d.cpp, строка 1007](../source/scene/e33815f4a32b24.html#f68)

Аргумент `axis` · Перечисление `SkeletonModifier3D.RotationAxis`

Устанавливает ось вращения в `joint` в списке суставов цепочки костей, когда `is_config_individual` имеет значение `true`.
Оси основаны на пространстве опорной позы. Если `axis` равен `SkeletonModifier3D.ROTATION_AXIS_CUSTOM`, можно указать любую ось.
Здесь опорная поза — это поза кости непосредственно перед симуляцией.
**Примечание:** Ось вращения и вектор направления не должны быть коллинеарными, чтобы избежать непреднамеренного вращения, поскольку [SpringBoneSimulator3D](type-SpringBoneSimulator3D.md) не учитывает силы скручивания.

<a id="entry-dd95e48b8ab47e"></a>

### `set_joint_rotation_axis_vector(index: int, joint: int, vector: Vector3) → void`

[spring_bone_simulator_3d.cpp, строка 1033](../source/scene/e33815f4a32b24.html#f70)

Задает вектор оси вращения для указанного сустава в костной цепи.
Этот вектор нормализуется внутренним процессом и представляет ось, вокруг которой может вращаться костная цепь.
Если длина вектора равна `0`, он считается синонимом `SkeletonModifier3D.ROTATION_AXIS_ALL`.

<a id="entry-ee7a4e83c3cf41"></a>

### `set_joint_stiffness(index: int, joint: int, stiffness: float) → void`

[spring_bone_simulator_3d.cpp, строка 938](../source/scene/e33815f4a32b24.html#f60)

Устанавливает силу жесткости в `joint` в списке суставов костной цепи, когда `is_config_individual` имеет значение `true`.

<a id="entry-f8442c3a43e962"></a>

### `set_radius(index: int, radius: float) → void`

[spring_bone_simulator_3d.cpp, строка 648](../source/scene/e33815f4a32b24.html#f28)

Устанавливает радиус сочленения цепочки костей. Используется для перемещения и скольжения с [SpringBoneCollision3D](type-SpringBoneCollision3D.md) в списке столкновений.
Значение масштабируется `set_radius_damping_curve` и кэшируется в каждой настройке сочленения в списке сочленений.

<a id="entry-f9c6385e67bb7b"></a>

### `set_radius_damping_curve(index: int, curve: Curve) → void`

[spring_bone_simulator_3d.cpp, строка 662](../source/scene/e33815f4a32b24.html#f30)

Устанавливает кривую демпфирования радиуса сустава костной цепи.

<a id="entry-4f3dbfab550dad"></a>

### `set_root_bone(index: int, bone: int) → void`

[spring_bone_simulator_3d.cpp, строка 457](../source/scene/e33815f4a32b24.html#f7)

Устанавливает индекс корневой кости цепочки костей.

<a id="entry-4ab092ffa1545c"></a>

### `set_root_bone_name(index: int, bone_name: String) → void`

[spring_bone_simulator_3d.cpp, строка 443](../source/scene/e33815f4a32b24.html#f5)

Задает имя корневой кости цепочки костей.

<a id="entry-023a3a1ba88992"></a>

### `set_rotation_axis(index: int, axis: int) → void`

[spring_bone_simulator_3d.cpp, строка 799](../source/scene/e33815f4a32b24.html#f46)

Аргумент `axis` · Перечисление `SkeletonModifier3D.RotationAxis`

Задает ось вращения цепочки костей. Если задана конкретная ось, она действует как шарнирный сустав. Значение кэшируется в настройках каждого сустава в списке суставов.
Оси основаны на пространстве опорной позы. Если `axis` равен `SkeletonModifier3D.ROTATION_AXIS_CUSTOM`, можно указать любую ось.
Здесь опорная поза — это поза кости непосредственно перед симуляцией.
**Примечание:** Вектор оси вращения и вектор направления не должны быть коллинеарными, чтобы избежать непреднамеренного вращения, поскольку [SpringBoneSimulator3D](type-SpringBoneSimulator3D.md) не учитывает силы скручивания.

<a id="entry-c040f8e0265436"></a>

### `set_rotation_axis_vector(index: int, vector: Vector3) → void`

[spring_bone_simulator_3d.cpp, строка 814](../source/scene/e33815f4a32b24.html#f48)

Задает вектор оси вращения цепочки костей. Значение кэшируется в каждой настройке сустава в списке суставов.
Этот вектор нормализуется внутренним процессом и представляет ось, вокруг которой может вращаться цепочка костей.
Если длина вектора равна `0`, он считается синонимом `SkeletonModifier3D.ROTATION_AXIS_ALL`.

<a id="entry-d6fb747a16dcb6"></a>

### `set_stiffness(index: int, stiffness: float) → void`

[spring_bone_simulator_3d.cpp, строка 682](../source/scene/e33815f4a32b24.html#f32)

Устанавливает силу жесткости цепи костей. Чем больше значение, тем быстрее она восстанавливается до исходной позы.
Если `stiffness` равен `0`, измененная поза не вернется к исходной позе.
Значение масштабируется `set_stiffness_damping_curve` и кэшируется в каждой настройке сустава в списке суставов.

<a id="entry-cb52a14f39d959"></a>

### `set_stiffness_damping_curve(index: int, curve: Curve) → void`

[spring_bone_simulator_3d.cpp, строка 696](../source/scene/e33815f4a32b24.html#f34)

Устанавливает кривую демпфирования силы жесткости костной цепи.

## Свойства

<a id="entry-b5aae8f6113d21"></a>

### `external_force`

Тип `Vector3` · Запись `set_external_force` · Чтение `get_external_force` · По умолчанию `Vector3(0, 0, 0)`

Постоянная сила, которая всегда воздействует на кости. Она равна результату, когда родитель [Skeleton3D](type-Skeleton3D.md) движется с этой скоростью в противоположном направлении.
Это полезно для таких эффектов, как ветер и антигравитация.

<a id="entry-6b5e771efb7e63"></a>

### `mutable_bone_axes`

Тип `bool` · Запись `set_mutable_bone_axes` · Чтение `are_bone_axes_mutable` · По умолчанию `true`

Если `true`, решатель извлекает ось кости из положения кости каждый кадр.
Если `false`, решатель извлекает ось кости из состояния покоя кости и кэширует её, что немного повышает производительность, но изменения положения кости, внесённые до обработки этого [SpringBoneSimulator3D](type-SpringBoneSimulator3D.md), игнорируются.

<a id="entry-f5c856618210e4"></a>

### `setting_count`

Тип `int` · Запись `set_setting_count` · Чтение `get_setting_count` · По умолчанию `0`

Количество настроек.

## Константы и перечисления

<a id="entry-d8a81ef7a6b7a5"></a>

### `CENTER_FROM_WORLD_ORIGIN`

Значение `0` · Перечисление `CenterFrom`

Начало координат мира определяется как центр.

<a id="entry-858bc93393dd94"></a>

### `CENTER_FROM_NODE`

Значение `1` · Перечисление `CenterFrom`

[Node3D](type-Node3D.md), указанный `set_center_node`, определяется как центр.
Если [Node3D](type-Node3D.md) не найден, родительский [Skeleton3D](type-Skeleton3D.md) рассматривается как центр.

<a id="entry-e074af110c1964"></a>

### `CENTER_FROM_BONE`

Значение `2` · Перечисление `CenterFrom`

Начало позы кости родителя [Skeleton3D](type-Skeleton3D.md), указанное в `set_center_bone`, определяется как центр.
Если [Node3D](type-Node3D.md) не найден, родитель [Skeleton3D](type-Skeleton3D.md) рассматривается как центр.

## Дополнительные методы в дампе Windows

<a id="entry-e1f94580807e01"></a>

### `set_setting_count(count: int) → void`

[spring_bone_simulator_3d.cpp, строка 846](../source/scene/e33815f4a32b24.html#f50)

Записывает значение свойства `setting_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d03b955d3a272f"></a>

### `get_setting_count() → int`

[spring_bone_simulator_3d.cpp, строка 866](../source/scene/e33815f4a32b24.html#f51)

Возвращает значение свойства `setting_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e9f2cd14e933b6"></a>

### `set_external_force(force: Vector3) → void`

[spring_bone_simulator_3d.cpp, строка 1218](../source/scene/e33815f4a32b24.html#f87)

Записывает значение свойства `external_force`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4485c92f1343d6"></a>

### `get_external_force() → Vector3`

[spring_bone_simulator_3d.cpp, строка 1222](../source/scene/e33815f4a32b24.html#f88)

Возвращает значение свойства `external_force`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-33bf601690450d"></a>

### `set_mutable_bone_axes(enabled: bool) → void`

[spring_bone_simulator_3d.cpp, строка 1226](../source/scene/e33815f4a32b24.html#f89)

Записывает значение свойства `mutable_bone_axes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c17447cbfa7c80"></a>

### `are_bone_axes_mutable() → bool`

[spring_bone_simulator_3d.cpp, строка 1233](../source/scene/e33815f4a32b24.html#f90)

Возвращает значение свойства `mutable_bone_axes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/spring_bone_simulator_3d.compat.inc](../source/scene/c9489fdd298869.html)
- [scene/3d/spring_bone_simulator_3d.cpp](../source/scene/e33815f4a32b24.html)
- [scene/3d/spring_bone_simulator_3d.h](../source/scene/13b35239cc9ab2.html)
