# Skeleton3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Skeleton3D.xml)

Узел, содержащий иерархию костей, используемый для создания трехмерной скелетной анимации.

[Skeleton3D](type-Skeleton3D.md) предоставляет интерфейс для управления иерархией костей, включая позу, покой и анимацию (см. [Animation](type-Animation.md)). Он также может использовать физику ragdoll.
Общее преобразование кости относительно скелета определяется позой кости. Остаток кости определяет начальное преобразование позы кости.
Обратите внимание, что «глобальная поза» ниже относится к общему преобразованию кости относительно скелета, поэтому это не фактическое глобальное/мировое преобразование кости.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Методы

<a id="entry-177661b4b47180"></a>

### `add_bone(name: String) → int`

[skeleton_3d.cpp, строка 607](../source/scene/15517aa247c8a9.html#f28)

Добавляет новую кость с указанным именем. Возвращает индекс новой кости или `-1`, если этот метод не срабатывает.
**Примечание:** Имена костей должны быть уникальными, непустыми и не могут включать символы `:` и `/`.

<a id="entry-1eac839d40d981"></a>

### `advance(delta: float) → void`

[skeleton_3d.cpp, строка 430](../source/scene/15517aa247c8a9.html#f13)

Вручную переместите дочерние [SkeletonModifier3D](type-SkeletonModifier3D.md) на указанное время (в секундах).
**Примечание:** `delta` временно накапливается в [Skeleton3D](type-Skeleton3D.md), а отложенный процесс использует накопленное значение для обработки модификации.

<a id="entry-fe0a2991c4729e"></a>

### `clear_bones() → void`

[skeleton_3d.cpp, строка 828](../source/scene/15517aa247c8a9.html#f51)

Очистите этот скелет от всех костей.

<a id="entry-cfbd80856692ba"></a>

### `clear_bones_global_pose_override() → void`

[skeleton_3d.cpp, строка 1343](../source/scene/15517aa247c8a9.html#f81)

Удаляет глобальное переопределение позы для всех костей скелета.

**deprecated** 

<a id="entry-1cd0b4f6c1a468"></a>

### `create_skin_from_rest_transforms() → Skin`

[skeleton_3d.cpp, строка 986](../source/scene/15517aa247c8a9.html#f66)

Создаёт ресурс Skin из поз покоя костей Skeleton3D, формируя преобразования привязки для скелетной деформации.

<a id="entry-ac2f7a0f1e6d53"></a>

### `find_bone(name: String) → int`

[skeleton_3d.cpp, строка 624](../source/scene/15517aa247c8a9.html#f29)

Модификаторы `const`

Возвращает индекс кости, который соответствует `name` в качестве имени. Возвращает `-1`, если кости с таким именем не существует.

<a id="entry-7b601118f85766"></a>

### `force_update_all_bone_transforms() → void`

[skeleton_3d.cpp, строка 1069](../source/scene/15517aa247c8a9.html#f71)

Принудительно обновляет трансформации/позы костей для всех костей скелета.

**deprecated** Этот метод следует вызывать только внутренне.

<a id="entry-98d89b56b29ca6"></a>

### `force_update_bone_child_transform(bone_idx: int) → void`

Принудительно обновляет преобразование кости для кости с параметром `bone_idx` и всех ее дочерних элементов.

<a id="entry-6249e5b6c6b95a"></a>

### `get_bone_children(bone_idx: int) → PackedInt32Array`

[skeleton_3d.cpp, строка 761](../source/scene/15517aa247c8a9.html#f42)

Модификаторы `const`

Возвращает массив, содержащий индексы костей всех дочерних узлов переданной кости, `bone_idx`.

<a id="entry-7d15e6e3efc33e"></a>

### `get_bone_count() → int`

[skeleton_3d.cpp, строка 717](../source/scene/15517aa247c8a9.html#f38)

Модификаторы `const`

Возвращает количество костей в скелете.

<a id="entry-994476b873c4b8"></a>

### `get_bone_global_pose(bone_idx: int) → Transform3D`

[skeleton_3d.cpp, строка 569](../source/scene/15517aa247c8a9.html#f23)

Модификаторы `const`

Возвращает общую трансформацию указанной кости относительно скелета. Поскольку это относится к каркасу скелета, это не фактическая «глобальная» трансформация кости.
**Примечание:** Это глобальная поза, которую вы устанавливаете для скелета в процессе, окончательная глобальная поза может быть переопределена модификаторами в отложенном процессе, если вы хотите получить доступ к окончательной глобальной позе, используйте `SkeletonModifier3D.modification_processed`.

<a id="entry-e0b8c2d49b3fe0"></a>

### `get_bone_global_pose_no_override(bone_idx: int) → Transform3D`

[skeleton_3d.cpp, строка 1368](../source/scene/15517aa247c8a9.html#f84)

Модификаторы `const`

Возвращает общую трансформацию указанной кости относительно скелета, но без глобальных переопределений позы. Будучи относительно скелетного кадра, это не фактическая "глобальная" трансформация кости.

**deprecated** 

<a id="entry-fd6c9061b60651"></a>

### `get_bone_global_pose_override(bone_idx: int) → Transform3D`

[skeleton_3d.cpp, строка 1362](../source/scene/15517aa247c8a9.html#f83)

Модификаторы `const`

Возвращает глобальное преобразование переопределения позы для `bone_idx`.

**deprecated** 

<a id="entry-fa7a2a78769f6f"></a>

### `get_bone_global_rest(bone_idx: int) → Transform3D`

[skeleton_3d.cpp, строка 792](../source/scene/15517aa247c8a9.html#f46)

Модификаторы `const`

Возвращает глобальное преобразование rest для `bone_idx`.

<a id="entry-ff25befd414e19"></a>

### `get_bone_meta(bone_idx: int, key: StringName) → Variant`

[skeleton_3d.cpp, строка 652](../source/scene/15517aa247c8a9.html#f32)

Модификаторы `const`

Возвращает метаданные с заданным ключом `key` для кости по индексу `bone_idx`.

<a id="entry-d1ce46f55674fe"></a>

### `get_bone_meta_list(bone_idx: int) → StringName[]`

[skeleton_3d.cpp, строка 673](../source/scene/15517aa247c8a9.html#f34)

Модификаторы `const`

Возвращает список всех ключей метаданных для кости по индексу `bone_idx`.

<a id="entry-baf01e9fe8c5fb"></a>

### `get_bone_name(bone_idx: int) → String`

[skeleton_3d.cpp, строка 629](../source/scene/15517aa247c8a9.html#f30)

Модификаторы `const`

Возвращает имя кости по индексу `bone_idx`.

<a id="entry-0b320f0ed4e9e0"></a>

### `get_bone_parent(bone_idx: int) → int`

[skeleton_3d.cpp, строка 752](../source/scene/15517aa247c8a9.html#f41)

Модификаторы `const`

Возвращает индекс кости, которая является родителем кости в `bone_idx`. Если -1, то у кости нет родителя.
**Примечание:** Возвращаемая родительская кость всегда будет меньше, чем `bone_idx`.

<a id="entry-ab04f175a62301"></a>

### `get_bone_pose(bone_idx: int) → Transform3D`

[skeleton_3d.cpp, строка 933](../source/scene/15517aa247c8a9.html#f61)

Модификаторы `const`

Возвращает преобразование позы указанной кости.
**Примечание:** Это поза, которую вы устанавливаете для скелета в процессе, окончательная поза может быть переопределена модификаторами в отложенном процессе, если вы хотите получить доступ к окончательной позе, используйте `SkeletonModifier3D.modification_processed`.

<a id="entry-d0a2847c72f93b"></a>

### `get_bone_pose_position(bone_idx: int) → Vector3`

[skeleton_3d.cpp, строка 901](../source/scene/15517aa247c8a9.html#f56)

Модификаторы `const`

Возвращает положение позы кости в `bone_idx`. Возвращенный [Vector3](type-Vector3.md) находится в локальном координатном пространстве узла [Skeleton3D](type-Skeleton3D.md).

<a id="entry-b94da1ed109a5c"></a>

### `get_bone_pose_rotation(bone_idx: int) → Quaternion`

[skeleton_3d.cpp, строка 907](../source/scene/15517aa247c8a9.html#f57)

Модификаторы `const`

Возвращает вращение позы кости в `bone_idx`. Возвращаемый [Quaternion](type-Quaternion.md) является локальным для кости по отношению к вращению любых родительских костей.

<a id="entry-7ac5a39ab4ac30"></a>

### `get_bone_pose_scale(bone_idx: int) → Vector3`

[skeleton_3d.cpp, строка 913](../source/scene/15517aa247c8a9.html#f58)

Модификаторы `const`

Возвращает масштаб позы кости в `bone_idx`.

<a id="entry-570d8000a05df7"></a>

### `get_bone_rest(bone_idx: int) → Transform3D`

[skeleton_3d.cpp, строка 786](../source/scene/15517aa247c8a9.html#f45)

Модификаторы `const`

Возвращает rest преобразование для кости `bone_idx`.

<a id="entry-09e75aae808a5d"></a>

### `get_concatenated_bone_names() → StringName`

[skeleton_3d.cpp, строка 269](../source/scene/15517aa247c8a9.html#f10)

Модификаторы `const`

Возвращает все имена костей, объединенные запятыми (`,`) как один [StringName](type-StringName.md).
Полезно задать его как подсказку для свойства enum.

<a id="entry-6cffaa38057bc1"></a>

### `get_parentless_bones() → PackedInt32Array`

[skeleton_3d.cpp, строка 770](../source/scene/15517aa247c8a9.html#f43)

Модификаторы `const`

Возвращает массив со всеми костями, которые не имеют родителей. Другой способ взглянуть на это — это то, что он возвращает индексы всех костей, которые не зависят или не изменяются другими костями в Скелете.

<a id="entry-eb2b6be38fe557"></a>

### `get_version() → int`

[skeleton_3d.cpp, строка 603](../source/scene/15517aa247c8a9.html#f27)

Модификаторы `const`

Возвращает количество раз, когда иерархия костей изменялась в этом скелете, включая переименования.
Версия скелета не сериализуется: используется только в одном экземпляре Skeleton3D.
Используется для аннулирования кэшей в IK и других узлах, которые обрабатывают кости.

<a id="entry-fa6377cc6cd3b5"></a>

### `has_bone_meta(bone_idx: int, key: StringName) → bool`

[skeleton_3d.cpp, строка 682](../source/scene/15517aa247c8a9.html#f35)

Модификаторы `const`

Возвращает `true`, если кость с индексом `bone_idx` имеет метаданные с заданным `key`.

<a id="entry-a6573a3ec1dbed"></a>

### `is_bone_enabled(bone_idx: int) → bool`

[skeleton_3d.cpp, строка 811](../source/scene/15517aa247c8a9.html#f48)

Модификаторы `const`

Возвращает, включена ли поза кости для кости в `bone_idx`.

<a id="entry-e5bdfe768e0136"></a>

### `localize_rests() → void`

[skeleton_3d.cpp, строка 964](../source/scene/15517aa247c8a9.html#f64)

Возвращает все кости скелета в исходное (rest) положение.

<a id="entry-09aafebec18e92"></a>

### `physical_bones_add_collision_exception(exception: RID) → void`

[skeleton_3d.cpp, строка 1411](../source/scene/15517aa247c8a9.html#f90)

Добавляет исключение столкновения к физической кости.
Работает так же, как узел [RigidBody3D](type-RigidBody3D.md).

**deprecated** 

<a id="entry-8a5881fb1cc025"></a>

### `physical_bones_remove_collision_exception(exception: RID) → void`

[skeleton_3d.cpp, строка 1419](../source/scene/15517aa247c8a9.html#f91)

Удаляет исключение столкновения с физической костью.
Работает так же, как узел [RigidBody3D](type-RigidBody3D.md).

**deprecated** 

<a id="entry-25c2baef1a74d2"></a>

### `physical_bones_start_simulation(bones: StringName[] = []) → void`

Сообщает узлам [PhysicalBone3D](type-PhysicalBone3D.md) в скелете начать симуляцию и реагировать на физический мир.
При желании можно передать список имен костей, что позволит моделировать только переданные кости.

**deprecated** 

<a id="entry-ad582c3b0efff2"></a>

### `physical_bones_stop_simulation() → void`

[skeleton_3d.cpp, строка 1393](../source/scene/15517aa247c8a9.html#f88)

Сообщает узлам [PhysicalBone3D](type-PhysicalBone3D.md) в скелете о необходимости прекратить симуляцию.

**deprecated** 

<a id="entry-e7bffa113850a0"></a>

### `register_skin(skin: Skin) → SkinReference`

[skeleton_3d.cpp, строка 1027](../source/scene/15517aa247c8a9.html#f67)

Привязывает указанный Skin к скелету.

<a id="entry-3b08d312fe29cf"></a>

### `reset_bone_pose(bone_idx: int) → void`

[skeleton_3d.cpp, строка 919](../source/scene/15517aa247c8a9.html#f59)

Устанавливает позу кости в положение покоя для `bone_idx`.

<a id="entry-548407ca6d419e"></a>

### `reset_bone_poses() → void`

[skeleton_3d.cpp, строка 927](../source/scene/15517aa247c8a9.html#f60)

Устанавливает все положения костей в положение покоя.

<a id="entry-3d74db5d6b1cc0"></a>

### `set_bone_enabled(bone_idx: int, enabled: bool = true) → void`

[skeleton_3d.cpp, строка 801](../source/scene/15517aa247c8a9.html#f47)

Отключает позу кости в `bone_idx` если `false`, включает позу кости если `true`.

<a id="entry-c694088aa3a1f9"></a>

### `set_bone_global_pose(bone_idx: int, pose: Transform3D) → void`

[skeleton_3d.cpp, строка 576](../source/scene/15517aa247c8a9.html#f24)

Устанавливает глобальное преобразование позы, `pose`, для кости в `bone_idx`.
**Примечание:** Если были изменены другие позы костей, этот метод выполняет грязный пересчет поз и приведет к ухудшению производительности. Если вы знаете, что будет применено несколько глобальных поз, рассмотрите возможность использования `set_bone_pose` с предварительным расчетом.

<a id="entry-0481057466a148"></a>

### `set_bone_global_pose_override(bone_idx: int, pose: Transform3D, amount: float, persistent: bool = false) → void`

[skeleton_3d.cpp, строка 1352](../source/scene/15517aa247c8a9.html#f82)

Устанавливает глобальное преобразование позы, `pose`, для кости в `bone_idx`.
`amount` — это сила интерполяции, которая будет использоваться при применении позы, а `persistent` определяет, останется ли примененная поза.
**Примечание:** Преобразование позы должно быть глобальным! Чтобы преобразовать мировое преобразование из [Node3D](type-Node3D.md) в глобальную позу кости, умножьте `Transform3D.affine_inverse` узла `Node3D.global_transform` на желаемое мировое преобразование.

**deprecated** 

<a id="entry-26920fc78f8c14"></a>

### `set_bone_meta(bone_idx: int, key: StringName, value: Variant) → void`

[skeleton_3d.cpp, строка 689](../source/scene/15517aa247c8a9.html#f36)

Устанавливает метаданные с заданным значением `key` равным `value` для кости с индексом `bone_idx`.

<a id="entry-87eae940e91139"></a>

### `set_bone_name(bone_idx: int, name: String) → void`

[skeleton_3d.cpp, строка 635](../source/scene/15517aa247c8a9.html#f31)

Устанавливает имя кости `name` для кости с параметром `bone_idx`.

<a id="entry-b2bf79090c91ac"></a>

### `set_bone_parent(bone_idx: int, parent_idx: int) → void`

[skeleton_3d.cpp, строка 721](../source/scene/15517aa247c8a9.html#f39)

Устанавливает индекс кости `parent_idx` как родительский для кости в `bone_idx`. Если -1, то у кости нет родителя.
**Примечание:** `parent_idx` должен быть меньше `bone_idx`.

<a id="entry-addd8a2765050f"></a>

### `set_bone_pose(bone_idx: int, pose: Transform3D) → void`

[skeleton_3d.cpp, строка 845](../source/scene/15517aa247c8a9.html#f52)

Устанавливает преобразование позы `pose` для кости с `bone_idx`.

<a id="entry-660c898a0b7cb6"></a>

### `set_bone_pose_position(bone_idx: int, position: Vector3) → void`

[skeleton_3d.cpp, строка 861](../source/scene/15517aa247c8a9.html#f53)

Устанавливает положение позы кости в `bone_idx` на `position`. `position` — это [Vector3](type-Vector3.md), описывающий положение, локальное по отношению к узлу [Skeleton3D](type-Skeleton3D.md).

<a id="entry-906a517c8fa177"></a>

### `set_bone_pose_rotation(bone_idx: int, rotation: Quaternion) → void`

[skeleton_3d.cpp, строка 874](../source/scene/15517aa247c8a9.html#f54)

Устанавливает вращение позы кости в `bone_idx` на `rotation`. `rotation` — это [Quaternion](type-Quaternion.md), описывающий вращение в локальном координатном пространстве кости относительно вращения любых родительских костей.

<a id="entry-32ad14197a6ac5"></a>

### `set_bone_pose_scale(bone_idx: int, scale: Vector3) → void`

[skeleton_3d.cpp, строка 887](../source/scene/15517aa247c8a9.html#f55)

Устанавливает масштаб позы кости в `bone_idx` на `scale`.

<a id="entry-6c4de3a318f7e4"></a>

### `set_bone_rest(bone_idx: int, rest: Transform3D) → void`

[skeleton_3d.cpp, строка 777](../source/scene/15517aa247c8a9.html#f44)

Устанавливает rest преобразование для кости `bone_idx`.

<a id="entry-e0eafa97b44064"></a>

### `unparent_bone_and_rest(bone_idx: int) → void`

[skeleton_3d.cpp, строка 733](../source/scene/15517aa247c8a9.html#f40)

Делает кость `bone_idx` без родительской, и устанавливает ее положение покоя в положение родительской кости перед сбросом.

## Свойства

<a id="entry-6d565a6e56ab5f"></a>

### `animate_physical_bones`

Тип `bool` · Запись `set_animate_physical_bones` · Чтение `get_animate_physical_bones` · По умолчанию `true`

Если вы следуете рекомендуемому рабочему процессу и явно указываете [PhysicalBoneSimulator3D](type-PhysicalBoneSimulator3D.md) как дочерний элемент [Skeleton3D](type-Skeleton3D.md), вы можете контролировать, будет ли он затронут raycasting без запуска `physical_bones_start_simulation`, с помощью его `SkeletonModifier3D.active`.
Однако для старых (устаревших) конфигураций [Skeleton3D](type-Skeleton3D.md) имеет внутренний виртуальный [PhysicalBoneSimulator3D](type-PhysicalBoneSimulator3D.md) для совместимости. Это свойство управляет внутренним виртуальным [PhysicalBoneSimulator3D](type-PhysicalBoneSimulator3D.md) `SkeletonModifier3D.active`.

**deprecated** 

<a id="entry-8dae3a0ee7b44c"></a>

### `modifier_callback_mode_process`

Тип `int` · Запись `set_modifier_callback_mode_process` · Чтение `get_modifier_callback_mode_process` · Перечисление `Skeleton3D.ModifierCallbackModeProcess` · По умолчанию `1`

Устанавливает время обработки для модификатора.

<a id="entry-ea3f34bd216eb3"></a>

### `motion_scale`

Тип `float` · Запись `set_motion_scale` · Чтение `get_motion_scale` · По умолчанию `1.0`

Умножает анимацию положения трека в 3D.
**Примечание:** Если это значение не равно `1.0`, ключевое значение в анимации не будет соответствовать фактическому значению положения.

<a id="entry-35505c21226999"></a>

### `show_rest_only`

Тип `bool` · Запись `set_show_rest_only` · Чтение `is_show_rest_only` · По умолчанию `false`

Если `true`, то кости возвращаются в исходную позу покоя, независимо от их значений. В редакторе это также предотвращает редактирование костей.

## Сигналы

<a id="entry-7f60a91233d629"></a>

### `bone_enabled_changed(bone_idx: int)`

Выдается, когда кость в `bone_idx` переключается с помощью `set_bone_enabled`. Используйте `is_bone_enabled` для проверки нового значения.

<a id="entry-80566ecd8fd6f5"></a>

### `bone_list_changed()`

Вызывается при изменении списка костей, например, при вызове `add_bone`, `set_bone_parent`, `unparent_bone_and_rest` или `clear_bones`.

<a id="entry-37e9b2336d8da3"></a>

### `pose_updated()`

Выдается при обновлении позы.
**Примечание:** Во время процесса обновления этот сигнал не срабатывает, поэтому модификация [SkeletonModifier3D](type-SkeletonModifier3D.md) не обнаруживается.

<a id="entry-f40eb33fe43093"></a>

### `rest_updated()`

Выдается при обновлении rest данных.

<a id="entry-a65fbf0c753247"></a>

### `show_rest_only_changed()`

Вызывается при изменении значения `show_rest_only`.

<a id="entry-83de87a6e294c6"></a>

### `skeleton_updated()`

Выдается, когда рассчитана окончательная поза, будет применена к skin'у в процессе обновления.
Это означает, что вся обработка [SkeletonModifier3D](type-SkeletonModifier3D.md) завершена. Чтобы обнаружить завершение обработки каждого [SkeletonModifier3D](type-SkeletonModifier3D.md), используйте `SkeletonModifier3D.modification_processed`.

## Константы и перечисления

<a id="entry-841185df19c20b"></a>

### `NOTIFICATION_UPDATE_SKELETON`

Значение `50`

Уведомление получено, когда поза этого скелета должна быть обновлена. В этом случае это вызывается только один раз за кадр в отложенном процессе.

<a id="entry-263c03203a1fdf"></a>

### `MODIFIER_CALLBACK_MODE_PROCESS_PHYSICS`

Значение `0` · Перечисление `ModifierCallbackModeProcess`

Установите флаг для обработки изменений во время физических кадров (см. `Node.NOTIFICATION_INTERNAL_PHYSICS_PROCESS`).

<a id="entry-f24c67500e9566"></a>

### `MODIFIER_CALLBACK_MODE_PROCESS_IDLE`

Значение `1` · Перечисление `ModifierCallbackModeProcess`

Установите флаг для модификации процесса во время кадров процесса (см. `Node.NOTIFICATION_INTERNAL_PROCESS`).

<a id="entry-1b14d96ea92d7b"></a>

### `MODIFIER_CALLBACK_MODE_PROCESS_MANUAL`

Значение `2` · Перечисление `ModifierCallbackModeProcess`

Не обрабатывать модификации. Используйте `advance` для ручной обработки модификации.

## Дополнительные методы в дампе Windows

<a id="entry-fc033774abe6fe"></a>

### `set_motion_scale(motion_scale: float) → void`

[skeleton_3d.cpp, строка 588](../source/scene/15517aa247c8a9.html#f25)

Записывает значение свойства `motion_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7d4247a6d9bf14"></a>

### `get_motion_scale() → float`

[skeleton_3d.cpp, строка 596](../source/scene/15517aa247c8a9.html#f26)

Возвращает значение свойства `motion_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-979e5daf802c6b"></a>

### `set_show_rest_only(enabled: bool) → void`

[skeleton_3d.cpp, строка 817](../source/scene/15517aa247c8a9.html#f49)

Записывает значение свойства `show_rest_only`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fe52b5dacb0425"></a>

### `is_show_rest_only() → bool`

[skeleton_3d.cpp, строка 824](../source/scene/15517aa247c8a9.html#f50)

Возвращает значение свойства `show_rest_only`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-854019bb8192ee"></a>

### `set_modifier_callback_mode_process(mode: enum::Skeleton3D.ModifierCallbackModeProcess) → void`

[skeleton_3d.cpp, строка 438](../source/scene/15517aa247c8a9.html#f14)

Записывает значение свойства `modifier_callback_mode_process`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a71d8f5098b482"></a>

### `get_modifier_callback_mode_process() → enum::Skeleton3D.ModifierCallbackModeProcess`

[skeleton_3d.cpp, строка 446](../source/scene/15517aa247c8a9.html#f15)

Возвращает значение свойства `modifier_callback_mode_process`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-202b1c3d7bf0f7"></a>

### `set_animate_physical_bones(enabled: bool) → void`

[skeleton_3d.cpp, строка 1380](../source/scene/15517aa247c8a9.html#f86)

Записывает значение свойства `animate_physical_bones`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5fffd5c8096b67"></a>

### `get_animate_physical_bones() → bool`

[skeleton_3d.cpp, строка 1389](../source/scene/15517aa247c8a9.html#f87)

Возвращает значение свойства `animate_physical_bones`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/skeleton_3d.compat.inc](../source/scene/f041ba0467181c.html)
- [scene/3d/skeleton_3d.cpp](../source/scene/15517aa247c8a9.html)
