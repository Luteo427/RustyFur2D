# SkeletonIK3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SkeletonIK3D.xml)

Узел, используемый для поворота всех костей цепочки костей [Skeleton3D](type-Skeleton3D.md) таким образом, чтобы разместить конечную кость в желаемом трехмерном положении.

SkeletonIK3D используется для вращения всех костей цепочки костей [Skeleton3D](type-Skeleton3D.md) таким образом, чтобы поместить конечную кость в желаемое положение в 3D. Типичный сценарий для IK в играх — поместить ноги персонажа на землю или руки персонажа на удерживаемый в данный момент объект. SkeletonIK использует FabrikInverseKinematic внутренне для решения цепочки костей и применяет результаты к свойству [Skeleton3D](type-Skeleton3D.md) `bones_global_pose_override` для всех затронутых костей в цепочке. При полном применении это перезаписывает любое преобразование костей из [Animation](type-Animation.md) или пользовательских поз костей, установленных пользователями. Применяемое количество можно контролировать с помощью свойства `SkeletonModifier3D.influence`.


```
# Автоматически применять эффект IK к каждому новому кадру (не к текущему)
skeleton_ik_node.start()

# Применить эффект IK только к текущему кадру
skeleton_ik_node.start(true)

# Остановить эффект IK и сбросить bones_global_pose_override на скелете
skeleton_ik_node.stop()

# Применить полный эффект IK
skeleton_ik_node.set_influence(1.0)

# Применить половины эффекта IK
skeleton_ik_node.set_influence(0.5)

# Применить нулевой эффект IK (значение 0,01 или ниже также удаляет bones_global_pose_override для скелета)
skeleton_ik_node.set_influence(0.0)
```

**deprecated** 

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-8349f711bb188a"></a>

### `get_parent_skeleton() → Skeleton3D`

[skeleton_ik_3d.cpp, строка 481](../source/scene/43f956a02ca745.html#f36)

Модификаторы `const`

Возвращает родительский узел [Skeleton3D](type-Skeleton3D.md), который присутствовал, когда SkeletonIK вошел в дерево сцены. Возвращает `null`, если родительский узел не был узлом [Skeleton3D](type-Skeleton3D.md), когда SkeletonIK3D вошел в дерево сцены.

<a id="entry-d75c82f3977afc"></a>

### `is_running() → bool`

[skeleton_ik_3d.cpp, строка 485](../source/scene/43f956a02ca745.html#f37)

Возвращает `true`, если SkeletonIK применяет эффекты IK на продолжающихся кадрах к костям [Skeleton3D](type-Skeleton3D.md). Возвращает `false`, если SkeletonIK остановлен или `start` был использован с параметром `one_time`, установленным на `true`.

<a id="entry-63ec12a322c305"></a>

### `start(one_time: bool = false) → void`

[skeleton_ik_3d.cpp, строка 489](../source/scene/43f956a02ca745.html#f38)

Начинает применять эффекты IK в каждом кадре к костям [Skeleton3D](type-Skeleton3D.md), но вступит в силу только со следующего кадра. Если `one_time` равен `true`, это вступит в силу немедленно, но также сбросится в следующем кадре.

<a id="entry-9e81009e2a0a63"></a>

### `stop() → void`

[skeleton_ik_3d.cpp, строка 499](../source/scene/43f956a02ca745.html#f39)

Прекращает применение эффектов IK в каждом кадре к костям [Skeleton3D](type-Skeleton3D.md), а также вызывает `Skeleton3D.clear_bones_global_pose_override` для удаления существующих переопределений для всех костей.

## Свойства

<a id="entry-e834394900b43e"></a>

### `interpolation`

Тип `float` · Запись `set_interpolation` · Чтение `get_interpolation`

Значение интерполяции для того, насколько результаты IK применяются к текущей цепочке костей скелета. Значение `1.0` полностью перезапишет все преобразования костей скелета, а значение `0.0` визуально отключит SkeletonIK.

**deprecated** Вместо этого используйте `SkeletonModifier3D.influence`.

<a id="entry-9021101f2618f7"></a>

### `magnet`

Тип `Vector3` · Запись `set_magnet_position` · Чтение `get_magnet_position` · По умолчанию `Vector3(0, 0, 0)`

Вторичное целевое положение (первое — свойство `target` или `target_node`) для цепи IK. Используйте положение магнита (целевой полюс) для управления изгибом цепи IK. Работает только в том случае, если в цепочке костей больше 2 костей. Положение кости средней цепи будет линейно интерполировано с положением магнита.

<a id="entry-cc0e2e5860018a"></a>

### `max_iterations`

Тип `int` · Запись `set_max_iterations` · Чтение `get_max_iterations` · По умолчанию `10`

Количество итерационных циклов, используемых решателем IK для получения более точных (и элегантных) результатов костной цепи.

<a id="entry-4c117609f6a7cc"></a>

### `min_distance`

Тип `float` · Запись `set_min_distance` · Чтение `get_min_distance` · По умолчанию `0.01`

Минимальное расстояние между костью и целью. Если расстояние меньше этого значения, решатель IK останавливает дальнейшие итерации.

<a id="entry-5e54b52c466016"></a>

### `override_tip_basis`

Тип `bool` · Запись `set_override_tip_basis` · Чтение `is_override_tip_basis` · По умолчанию `true`

Если `true`, то вращение кончика кости перезаписывается вращением `target` (или `target_node`, если определено).

<a id="entry-6fe4cb07080f0b"></a>

### `root_bone`

Тип `StringName` · Запись `set_root_bone` · Чтение `get_root_bone` · По умолчанию `&""`

Название текущей корневой кости, первой кости в цепочке IK.

<a id="entry-e1625b828e93e3"></a>

### `target`

Тип `Transform3D` · Запись `set_target_transform` · Чтение `get_target_transform` · По умолчанию `Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)`

Первая цель цепи IK, где размещается кончик кости, и, если `override_tip_basis` равно `true`, как поворачивается кончик кости. Если доступен путь `target_node`, то вместо этого используется преобразование узлов, а это свойство игнорируется.

<a id="entry-981552baf48296"></a>

### `target_node`

Тип `NodePath` · Запись `set_target_node` · Чтение `get_target_node` · По умолчанию `NodePath("")`

Целевой узел [NodePath](type-NodePath.md) для цепочки IK. Если доступно, вместо свойства `target` используется текущий [Transform3D](type-Transform3D.md) узла.

<a id="entry-d2dc9f1b255eb8"></a>

### `tip_bone`

Тип `StringName` · Запись `set_tip_bone` · Чтение `get_tip_bone` · По умолчанию `&""`

Имя текущей конечной кости, последней кости в цепочке IK, размещенной в преобразовании `target` (или `target_node`, если оно определено).

<a id="entry-e307a85943f0ad"></a>

### `use_magnet`

Тип `bool` · Запись `set_use_magnet` · Чтение `is_using_magnet` · По умолчанию `false`

Если `true`, то указывает решателю IK учитывать вторичную цель магнита (цель полюса) при расчете костной цепи. Используйте положение магнита (цель полюса) для управления изгибом цепи IK.

## Дополнительные методы в дампе Windows

<a id="entry-aa57e73aef55da"></a>

### `set_root_bone(root_bone: StringName) → void`

[skeleton_ik_3d.cpp, строка 402](../source/scene/43f956a02ca745.html#f18)

Записывает значение свойства `root_bone`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1c4d3b4d94e1d5"></a>

### `get_root_bone() → StringName`

[skeleton_ik_3d.cpp, строка 407](../source/scene/43f956a02ca745.html#f19)

Возвращает значение свойства `root_bone`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-755db39cbb22c8"></a>

### `set_tip_bone(tip_bone: StringName) → void`

[skeleton_ik_3d.cpp, строка 411](../source/scene/43f956a02ca745.html#f20)

Записывает значение свойства `tip_bone`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4886bd0a9f946d"></a>

### `get_tip_bone() → StringName`

[skeleton_ik_3d.cpp, строка 416](../source/scene/43f956a02ca745.html#f21)

Возвращает значение свойства `tip_bone`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-296b00f0107be1"></a>

### `set_target_transform(target: Transform3D) → void`

[skeleton_ik_3d.cpp, строка 430](../source/scene/43f956a02ca745.html#f24)

Записывает значение свойства `target`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9b0d00bef5bb90"></a>

### `get_target_transform() → Transform3D`

[skeleton_ik_3d.cpp, строка 435](../source/scene/43f956a02ca745.html#f25)

Возвращает значение свойства `target`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f0b1b333dc43bb"></a>

### `set_target_node(node: NodePath) → void`

[skeleton_ik_3d.cpp, строка 439](../source/scene/43f956a02ca745.html#f26)

Записывает значение свойства `target_node`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59a457204b4886"></a>

### `get_target_node() → NodePath`

[skeleton_ik_3d.cpp, строка 445](../source/scene/43f956a02ca745.html#f27)

Возвращает значение свойства `target_node`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-16d09c26487138"></a>

### `set_override_tip_basis(override: bool) → void`

[skeleton_ik_3d.cpp, строка 449](../source/scene/43f956a02ca745.html#f28)

Записывает значение свойства `override_tip_basis`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a35f2bd3e667e6"></a>

### `is_override_tip_basis() → bool`

[skeleton_ik_3d.cpp, строка 453](../source/scene/43f956a02ca745.html#f29)

Возвращает значение свойства `override_tip_basis`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f756bbcf68a1b9"></a>

### `set_use_magnet(use: bool) → void`

[skeleton_ik_3d.cpp, строка 457](../source/scene/43f956a02ca745.html#f30)

Записывает значение свойства `use_magnet`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4a343bbadd5290"></a>

### `is_using_magnet() → bool`

[skeleton_ik_3d.cpp, строка 461](../source/scene/43f956a02ca745.html#f31)

Возвращает значение свойства `use_magnet`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-90fb4289b0b908"></a>

### `set_magnet_position(local_position: Vector3) → void`

[skeleton_ik_3d.cpp, строка 465](../source/scene/43f956a02ca745.html#f32)

Записывает значение свойства `magnet`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-52fe0d61db8596"></a>

### `get_magnet_position() → Vector3`

[skeleton_ik_3d.cpp, строка 469](../source/scene/43f956a02ca745.html#f33)

Возвращает значение свойства `magnet`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-41e08b99865159"></a>

### `set_min_distance(min_distance: float) → void`

[skeleton_ik_3d.cpp, строка 473](../source/scene/43f956a02ca745.html#f34)

Записывает значение свойства `min_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6ac9f94a25727f"></a>

### `get_min_distance() → float`

[skeleton_ik_3d.h, строка 173](../source/scene/56742c2a77563d.html#f2)

Возвращает значение свойства `min_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-91f76964d0f306"></a>

### `set_max_iterations(iterations: int) → void`

[skeleton_ik_3d.cpp, строка 477](../source/scene/43f956a02ca745.html#f35)

Записывает значение свойства `max_iterations`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-16c475ae0fc501"></a>

### `get_max_iterations() → int`

[skeleton_ik_3d.h, строка 176](../source/scene/56742c2a77563d.html#f3)

Возвращает значение свойства `max_iterations`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3a1b6f28ac2da5"></a>

### `set_interpolation(interpolation: float) → void`

Записывает значение свойства `interpolation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0168ee15b866a7"></a>

### `get_interpolation() → float`

Возвращает значение свойства `interpolation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/skeleton_ik_3d.cpp](../source/scene/43f956a02ca745.html)
- [scene/3d/skeleton_ik_3d.h](../source/scene/56742c2a77563d.html)
