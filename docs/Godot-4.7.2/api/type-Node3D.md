# Node3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Node3D.xml)

Базовый объект в трехмерном пространстве, наследуемый всеми трехмерными узлами.

Узел [Node3D](type-Node3D.md) является базовым представлением узла в трехмерном пространстве. Все остальные трехмерные узлы наследуются от этого класса.
Аффинные операции (перемещение, вращение, масштабирование) вычисляются в системе координат относительно родительского узла, если только `top_level` [Node3D](type-Node3D.md) не равен `true`. В этой системе координат аффинные операции соответствуют прямым аффинным операциям над `transform` [Node3D](type-Node3D.md). Термин *родительское пространство* относится к этой системе координат. Система координат, прикрепленная к самому [Node3D](type-Node3D.md), называется локальной системой координат объекта или *локальным пространством*.
**Примечание:** Если не указано иное, все методы, которым требуются параметры угла, должны получать углы в *радианах*. Чтобы преобразовать градусы в радианы, используйте `@GlobalScope.deg_to_rad`.
**Примечание:** В Godot 3 и более ранних версиях [Node3D](type-Node3D.md) назывался *Spatial*.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Introduction to 3D](../manual/tutorials/3d/introduction_to_3d.html)
- [All 3D Demos](https://github.com/godotengine/godot-demo-projects/tree/master/3d)

## Методы

<a id="entry-aa676979c4276b"></a>

### `add_gizmo(gizmo: Node3DGizmo) → void`

[node_3d.cpp, строка 917](../source/scene/6bc692b96c9e74.html#f48)

Прикрепляет заданный `gizmo` к этому узлу. Работает только в редакторе.
**Примечание:** `gizmo` должен быть [EditorNode3DGizmo](type-EditorNode3DGizmo.md). Тип аргумента — [Node3DGizmo](type-Node3DGizmo.md), чтобы избежать зависимости от классов редактора в [Node3D](type-Node3D.md).

<a id="entry-955c61b4f85a52"></a>

### `clear_gizmos() → void`

[node_3d.cpp, строка 946](../source/scene/6bc692b96c9e74.html#f50)

Очищает все объекты [EditorNode3DGizmo](type-EditorNode3DGizmo.md), прикрепленные к этому узлу. Работает только в редакторе.

<a id="entry-411b5575abaf3a"></a>

### `clear_subgizmo_selection() → void`

[node_3d.cpp, строка 900](../source/scene/6bc692b96c9e74.html#f47)

Отменяет выбор всех подэлементов для этого узла. Полезно вызывать, когда выбранный подэлемент может больше не существовать после изменения свойства. Работает только в редакторе.

<a id="entry-c499c907b6f608"></a>

### `force_update_transform() → void`

[node_3d.cpp, строка 1300](../source/scene/6bc692b96c9e74.html#f93)

Заставляет обновить `global_transform` узла, отправляя `NOTIFICATION_TRANSFORM_CHANGED`. Не удается, если узел не находится внутри дерева.
**Примечание:** Из соображений производительности изменения преобразования обычно накапливаются и применяются *один раз* в конце кадра. Обновление также распространяется на дочерние элементы [Node3D](type-Node3D.md). Поэтому используйте этот метод только тогда, когда вам нужно актуальное преобразование (например, во время физических операций).

<a id="entry-d531a3735e272f"></a>

### `get_gizmos() → Node3DGizmo[]`

[node_3d.cpp, строка 970](../source/scene/6bc692b96c9e74.html#f52)

Модификаторы `const`

Возвращает все объекты [EditorNode3DGizmo](type-EditorNode3DGizmo.md), прикрепленные к этому узлу. Работает только в редакторе.

<a id="entry-ffa4c5e1dd2760"></a>

### `get_global_transform_interpolated() → Transform3D`

[node_3d.cpp, строка 536](../source/scene/6bc692b96c9e74.html#f27)

При использовании интерполяции физики могут возникнуть обстоятельства, в которых вам захочется узнать интерполированное (отображаемое) преобразование узла, а не стандартное преобразование (которое может быть точным только до последнего физического тика).
Это особенно важно для кадровых операций, которые выполняются в `Node._process`, а не в `Node._physics_process`. Примерами являются [Camera3D](type-Camera3D.md)-ы, фокусирующиеся на узле, или поиск места для стрельбы лазерами в кадре, а не в такте физики.
**Примечание:** Эта функция создает интерполяционный насос на [Node3D](type-Node3D.md) при первом вызове, который может реагировать на сбросы интерполяции физики. Если у вас возникли проблемы с "полосами" при первоначальном следовании [Node3D](type-Node3D.md), обязательно вызовите `get_global_transform_interpolated` хотя бы один раз *перед* сбросом интерполяции физики [Node3D](type-Node3D.md).

<a id="entry-89920ce123b33e"></a>

### `get_parent_node_3d() → Node3D`

[node_3d.cpp, строка 690](../source/scene/6bc692b96c9e74.html#f31)

Модификаторы `const`

Возвращает родительский [Node3D](type-Node3D.md), который напрямую влияет на `global_transform` этого узла. Возвращает `null`, если родительского элемента не существует, родительский элемент не является [Node3D](type-Node3D.md) или `top_level` равен `true`.
**Примечание:** Этот метод не всегда эквивалентен `Node.get_parent`, который не учитывает `top_level`.

<a id="entry-1dea175a86fb50"></a>

### `get_world_3d() → World3D`

[node_3d.cpp, строка 1082](../source/scene/6bc692b96c9e74.html#f64)

Модификаторы `const`

Возвращает [World3D](type-World3D.md), в котором зарегистрирован этот узел.
Обычно это то же самое, что и мир, используемый областью просмотра этого узла (см. `Node.get_viewport` и `Viewport.find_world_3d`).

<a id="entry-5de1f9acd94a08"></a>

### `global_rotate(axis: Vector3, angle: float) → void`

[node_3d.cpp, строка 1218](../source/scene/6bc692b96c9e74.html#f80)

Поворачивает `global_basis` этого узла вокруг глобальной `axis` на заданный `angle`, в радианах. Эта операция вычисляется в глобальном пространстве (относительно мира) и сохраняет `global_position`.

<a id="entry-4c3ae5e1261d14"></a>

### `global_scale(scale: Vector3) → void`

[node_3d.cpp, строка 1225](../source/scene/6bc692b96c9e74.html#f81)

Масштабирует `global_basis` этого узла на заданный коэффициент `scale`. Эта операция вычисляется в глобальном пространстве (относительно мира) и сохраняет `global_position`.
**Примечание:** Этот метод не следует путать со свойством `scale`.

<a id="entry-d9dd54c7fdb108"></a>

### `global_translate(offset: Vector3) → void`

[node_3d.cpp, строка 1232](../source/scene/6bc692b96c9e74.html#f82)

Добавляет заданное перемещение `offset` к `global_position` узла в глобальном пространстве (относительно мира).

<a id="entry-89f45edb10a555"></a>

### `hide() → void`

[node_3d.cpp, строка 1115](../source/scene/6bc692b96c9e74.html#f67)

Предотвращает отображение этого узла. Эквивалентно установке `visible` в `false`. Это противоположно `show`.

<a id="entry-3947922e34aef8"></a>

### `is_local_transform_notification_enabled() → bool`

[node_3d.cpp, строка 1295](../source/scene/6bc692b96c9e74.html#f92)

Модификаторы `const`

Возвращает `true`, если узел получает `NOTIFICATION_LOCAL_TRANSFORM_CHANGED` всякий раз, когда изменяется `transform`. Это включается с помощью `set_notify_local_transform`.

<a id="entry-1a7269a18f2011"></a>

### `is_scale_disabled() → bool`

[node_3d.cpp, строка 1046](../source/scene/6bc692b96c9e74.html#f60)

Модификаторы `const`

Возвращает `true`, если `global_transform` этого узла автоматически ортонормализован. Это приводит к тому, что этот узел не выглядит искаженным, как если бы его глобальный масштаб был установлен на `Vector3.ONE` (или его отрицательный аналог). См. также `set_disable_scale` и `orthonormalize`.
**Примечание:** `transform` не затрагивается этой настройкой.

<a id="entry-5258ed9a6e8ac6"></a>

### `is_transform_notification_enabled() → bool`

[node_3d.cpp, строка 1285](../source/scene/6bc692b96c9e74.html#f90)

Модификаторы `const`

Возвращает `true`, если узел получает `NOTIFICATION_TRANSFORM_CHANGED` всякий раз, когда изменяется `global_transform`. Это включается с помощью `set_notify_transform`.

<a id="entry-55717c6b8ffaf8"></a>

### `is_visible_in_tree() → bool`

[node_3d.cpp, строка 1139](../source/scene/6bc692b96c9e74.html#f70)

Модификаторы `const`

Возвращает `true`, если этот узел находится внутри дерева сцены и свойство `visible` равно `true` для этого узла и всех его предков [Node3D](type-Node3D.md) *в последовательности*. Предок любого другого типа (например, [Node](type-Node.md) или [Node2D](type-Node2D.md)) нарушает последовательность. См. также `Node.get_parent`.
**Примечание:** Этот метод не может учитывать `VisualInstance3D.layers`, поэтому даже если этот метод возвращает `true`, узел может не быть отрисован.

<a id="entry-a279ad1077e808"></a>

### `look_at(target: Vector3, up: Vector3 = Vector3(0, 1, 0), use_model_front: bool = false) → void`

[node_3d.cpp, строка 1251](../source/scene/6bc692b96c9e74.html#f85)

Поворачивает узел так, чтобы локальная прямая ось (-Z, `Vector3.FORWARD`) указывала на позицию `target`. Эта операция вычисляется в глобальном пространстве (относительно мира).
Локальная ось вверх (+Y) указывает как можно ближе к вектору `up`, оставаясь перпендикулярной локальной прямой оси. Результирующее преобразование ортогонально, и масштаб сохраняется. Неравномерное масштабирование может работать некорректно.
Позиция `target` не может совпадать с позицией узла, вектор `up` не может быть `Vector3.ZERO`. Кроме того, направление от позиции узла к позиции `target` не может быть параллельным вектору `up`, чтобы избежать непреднамеренного вращения вокруг локальной оси Z.
Если `use_model_front` равно `true`, ось +Z (фронт актива) рассматривается как прямая (подразумевается, что +X слева) и указывает на позицию `target`. По умолчанию ось -Z (камера вперед) рассматривается как передняя (подразумевается, что +X справа).
**Примечание:** Этот метод не работает, если узел не находится в дереве сцены. При необходимости используйте вместо этого `look_at_from_position`.

<a id="entry-53b4b194e22c18"></a>

### `look_at_from_position(position: Vector3, target: Vector3, up: Vector3 = Vector3(0, 1, 0), use_model_front: bool = false) → void`

[node_3d.cpp, строка 1258](../source/scene/6bc692b96c9e74.html#f86)

Перемещает узел в указанное `position`, затем поворачивает узел так, чтобы он указывал на позицию `target`, аналогично `look_at`. Эта операция вычисляется в глобальном пространстве (относительно мира).

<a id="entry-ae8fb03a5e1e27"></a>

### `orthonormalize() → void`

[node_3d.cpp, строка 1239](../source/scene/6bc692b96c9e74.html#f83)

Ортонормализует `basis` этого узла. Этот метод устанавливает `scale` этого узла на `Vector3.ONE` (или ее отрицательный эквивалент), но сохраняет `position` и `rotation`. См. также `Transform3D.orthonormalized`.

<a id="entry-4653a6522f9fc0"></a>

### `rotate(axis: Vector3, angle: float) → void`

[node_3d.cpp, строка 1160](../source/scene/6bc692b96c9e74.html#f72)

Поворачивает `basis` этого узла вокруг `axis` на заданный `angle` в радианах. Эта операция вычисляется в родительском пространстве (относительно родителя) и сохраняет `position`.

<a id="entry-e4ad9c3731e8a8"></a>

### `rotate_object_local(axis: Vector3, angle: float) → void`

[node_3d.cpp, строка 1153](../source/scene/6bc692b96c9e74.html#f71)

Поворачивает `basis` этого узла вокруг `axis` на заданный `angle` в радианах. Эта операция вычисляется в локальном пространстве (относительно этого узла) и сохраняет `position`.

<a id="entry-ed9c9968e62408"></a>

### `rotate_x(angle: float) → void`

[node_3d.cpp, строка 1167](../source/scene/6bc692b96c9e74.html#f73)

Поворачивает `basis` этого узла вокруг оси X на заданный `angle` в радианах. Эта операция вычисляется в родительском пространстве (относительно родителя) и сохраняет `position`.

<a id="entry-ecbcb397fdae22"></a>

### `rotate_y(angle: float) → void`

[node_3d.cpp, строка 1174](../source/scene/6bc692b96c9e74.html#f74)

Поворачивает `basis` этого узла вокруг оси Y на заданный `angle` в радианах. Эта операция вычисляется в родительском пространстве (относительно родителя) и сохраняет `position`.

<a id="entry-faa862e2514e4c"></a>

### `rotate_z(angle: float) → void`

[node_3d.cpp, строка 1181](../source/scene/6bc692b96c9e74.html#f75)

Поворачивает `basis` этого узла вокруг оси Z на заданный `angle` в радианах. Эта операция вычисляется в родительском пространстве (относительно родителя) и сохраняет `position`.

<a id="entry-e03b5ee35f88ba"></a>

### `scale_object_local(scale: Vector3) → void`

[node_3d.cpp, строка 1211](../source/scene/6bc692b96c9e74.html#f79)

Масштабирует `basis` этого узла на заданный фактор `scale`. Эта операция вычисляется в локальном пространстве (относительно этого узла) и сохраняет `position`.

<a id="entry-83fc44d3882d56"></a>

### `set_disable_scale(disable: bool) → void`

[node_3d.cpp, строка 1041](../source/scene/6bc692b96c9e74.html#f59)

Если `true`, `global_transform` этого узла автоматически ортонормализуется. Это приводит к тому, что этот узел не выглядит искаженным, как если бы его глобальный масштаб был установлен на `Vector3.ONE` (или его отрицательный аналог). См. также `is_scale_disabled` и `orthonormalize`.
**Примечание:** `transform` не затрагивается этой настройкой.

<a id="entry-f0c46c0eda502c"></a>

### `set_identity() → void`

[node_3d.cpp, строка 1246](../source/scene/6bc692b96c9e74.html#f84)

Устанавливает `transform` этого узла в `Transform3D.IDENTITY`, что сбрасывает все преобразования в родительском пространстве (`position`, `rotation` и `scale`).

<a id="entry-75e2fb2d24fed3"></a>

### `set_ignore_transform_notification(enabled: bool) → void`

[node_3d.h, строка 193](../source/scene/aad40ab9647106.html#f3)

Если `true`, узел не получит `NOTIFICATION_TRANSFORM_CHANGED` или `NOTIFICATION_LOCAL_TRANSFORM_CHANGED`.
Может быть полезно вызвать этот метод при обработке этих уведомлений, чтобы предотвратить бесконечную рекурсию.

<a id="entry-2a242520462bb7"></a>

### `set_notify_local_transform(enable: bool) → void`

[node_3d.cpp, строка 1290](../source/scene/6bc692b96c9e74.html#f91)

Если `true`, узел будет получать `NOTIFICATION_LOCAL_TRANSFORM_CHANGED` всякий раз, когда изменяется `transform`.
**Примечание:** Некоторые 3D-узлы, такие как [CSGShape3D](type-CSGShape3D.md) или [CollisionShape3D](type-CollisionShape3D.md), автоматически включают это для правильной работы.

<a id="entry-8d3322fef24b2d"></a>

### `set_notify_transform(enable: bool) → void`

[node_3d.cpp, строка 1280](../source/scene/6bc692b96c9e74.html#f89)

keywords `set_notify_global_transform`

Если `true`, узел будет получать `NOTIFICATION_TRANSFORM_CHANGED` всякий раз, когда изменяется `global_transform`.
**Примечание:** Большинство 3D-узлов, таких как [VisualInstance3D](type-VisualInstance3D.md) или [CollisionObject3D](type-CollisionObject3D.md), автоматически включают это для корректной работы.
**Примечание:** В редакторе узлы будут распространять это уведомление своим дочерним элементам, если присоединен гизмо (см. `add_gizmo`).

<a id="entry-9fa9d6bdd78b37"></a>

### `set_subgizmo_selection(gizmo: Node3DGizmo, id: int, transform: Transform3D) → void`

[node_3d.cpp, строка 887](../source/scene/6bc692b96c9e74.html#f46)

Выбирает подэлемент `gizmo` с заданным `id` и задает его преобразование. Работает только в редакторе.
**Примечание:** Объект gizmo обычно является экземпляром [EditorNode3DGizmo](type-EditorNode3DGizmo.md), но тип аргумента сохраняется общим, чтобы избежать создания зависимости от классов редактора в [Node3D](type-Node3D.md).

<a id="entry-b037425d4b3781"></a>

### `show() → void`

[node_3d.cpp, строка 1110](../source/scene/6bc692b96c9e74.html#f66)

Позволяет отображать этот узел. Эквивалентно установке `visible` в `true`. Это противоположно `hide`.

<a id="entry-4091101497d7c2"></a>

### `to_global(local_point: Vector3) → Vector3`

[node_3d.cpp, строка 1275](../source/scene/6bc692b96c9e74.html#f88)

Модификаторы `const`

Возвращает `local_point`, преобразованный из локального пространства этого узла в глобальное пространство. Это противоположно `to_local`.

<a id="entry-0f10c7d2f6a97b"></a>

### `to_local(global_point: Vector3) → Vector3`

[node_3d.cpp, строка 1270](../source/scene/6bc692b96c9e74.html#f87)

Модификаторы `const`

Возвращает `global_point`, преобразованный из глобального пространства в локальное пространство этого узла. Это противоположно `to_global`.

<a id="entry-0be55924cb4e4a"></a>

### `translate(offset: Vector3) → void`

[node_3d.cpp, строка 1188](../source/scene/6bc692b96c9e74.html#f76)

Добавляет заданное смещение `offset` к позиции узла в локальном пространстве (относительно этого узла).
**Примечание:** Вместо этого предпочтительнее использовать `translate_object_local`, так как этот метод может быть изменен в будущем выпуске.
**Примечание:** Несмотря на соглашение об именовании, эта операция **не** вычисляется в родительском пространстве по соображениям совместимости. Чтобы перевести в родительском пространстве, добавьте `offset` к `position` (`node_3d.position += offset`).

<a id="entry-4c97c53fd33c48"></a>

### `translate_object_local(offset: Vector3) → void`

[node_3d.cpp, строка 1195](../source/scene/6bc692b96c9e74.html#f77)

keywords `move_local`

Добавляет заданное смещение `offset` к положению узла в локальном пространстве (относительно этого узла).

<a id="entry-68c9f8f875b251"></a>

### `update_gizmos() → void`

[node_3d.cpp, строка 865](../source/scene/6bc692b96c9e74.html#f45)

Обновляет все объекты [EditorNode3DGizmo](type-EditorNode3DGizmo.md), прикрепленные к этому узлу. Работает только в редакторе.

## Свойства

<a id="entry-f0785f730d0e42"></a>

### `basis`

Тип `Basis` · Запись `set_basis` · Чтение `get_basis`

Базис свойства `transform`. Представляет поворот, масштаб и сдвиг этого узла в родительском пространстве (относительно родительского узла).

<a id="entry-cdcf4094416dd6"></a>

### `global_basis`

Тип `Basis` · Запись `set_global_basis` · Чтение `get_global_basis`

Базис свойства `global_transform`. Представляет поворот, масштаб и сдвиг этого узла в глобальном пространстве (относительно мира).
**Примечание:** Если узел не находится внутри дерева, получение этого свойства завершается неудачей и возвращается `Basis.IDENTITY`.

<a id="entry-dd53d1f661f164"></a>

### `global_position`

Тип `Vector3` · Запись `set_global_position` · Чтение `get_global_position` · keywords `global_translation`

Глобальное положение (перемещение) этого узла в глобальном пространстве (относительно мира). Это эквивалентно `global_transform` и `Transform3D.origin`.
**Примечание:** Если узел не находится внутри дерева, получение этого свойства завершается неудачей и возвращается `Vector3.ZERO`.

<a id="entry-d1bcf66d798ae0"></a>

### `global_rotation`

Тип `Vector3` · Запись `set_global_rotation` · Чтение `get_global_rotation`

Глобальное вращение этого узла как [углы Эйлера](https://en.wikipedia.org/wiki/Euler_angles), в радианах и в глобальном пространстве (относительно мира). Это значение получается из вращения `global_basis`.
- `Vector3.x` — это угол вокруг глобальной оси X (pitch);
- `Vector3.y` — это угол вокруг глобальной оси Y (yaw);
- `Vector3.z` — это угол вокруг глобальной оси Z (roll).
**Примечание:** В отличие от `rotation`, это свойство всегда следует соглашению YXZ (`EULER_ORDER_YXZ`).
**Примечание:** Если узел не находится внутри дерева, получение этого свойства завершается ошибкой и возвращается `Vector3.ZERO`.

<a id="entry-6a8a415c98e0c5"></a>

### `global_rotation_degrees`

Тип `Vector3` · Запись `set_global_rotation_degrees` · Чтение `get_global_rotation_degrees`

`global_rotation` этого узла в градусах вместо радиан.
**Примечание:** Если узел не находится внутри дерева, получение этого свойства завершается неудачей и возвращается `Vector3.ZERO`.

<a id="entry-33ab3d6d9c60ad"></a>

### `global_transform`

Тип `Transform3D` · Запись `set_global_transform` · Чтение `get_global_transform`

Преобразование этого узла в глобальном пространстве (относительно мира). Содержит и представляет `global_position`, `global_rotation` и глобальный масштаб этого узла.
**Примечание:** Если узел не находится внутри дерева, получение этого свойства завершается неудачей и возвращается `Transform3D.IDENTITY`.

<a id="entry-f9f73e2e142a3f"></a>

### `position`

Тип `Vector3` · Запись `set_position` · Чтение `get_position` · По умолчанию `Vector3(0, 0, 0)` · keywords `translation`

Положение (перемещение) этого узла в родительском пространстве (относительно родительского узла). Это эквивалентно `transform` `Transform3D.origin`.

<a id="entry-c414e764f26956"></a>

### `quaternion`

Тип `Quaternion` · Запись `set_quaternion` · Чтение `get_quaternion`

Вращение этого узла, представленного как [Quaternion](type-Quaternion.md) в родительском пространстве (относительно родительского узла). Это значение получается из вращения `basis`.
**Примечание:** Кватернионы гораздо больше подходят для трехмерной математики, но менее интуитивны. Установка этого свойства может быть полезна для интерполяции (см. `Quaternion.slerp`).

<a id="entry-60156d91126a74"></a>

### `rotation`

Тип `Vector3` · Запись `set_rotation` · Чтение `get_rotation` · По умолчанию `Vector3(0, 0, 0)`

Вращение этого узла в виде [углов Эйлера](https://en.wikipedia.org/wiki/Euler_angles), в радианах и в родительском пространстве (относительно родительского узла). Это значение получается из вращения `basis`.
- `Vector3.x` — это угол вокруг локальной оси X (тангаж);
- `Vector3.y` — это угол вокруг локальной оси Y (рыскание);
- `Vector3.z` — это угол вокруг локальной оси Z (крен).
Порядок каждого последующего вращения можно изменить с помощью `rotation_order` (см. константы `EulerOrder`). В Godot углы Эйлера всегда используют внутренний порядок. По умолчанию используется внутренняя конвенция YXZ (`EULER_ORDER_YXZ`).
**Примечание:** Это свойство редактируется в градусах в инспекторе. Если вы хотите использовать градусы в скрипте, используйте `rotation_degrees`.

<a id="entry-bd666dbb6d0112"></a>

### `rotation_degrees`

Тип `Vector3` · Запись `set_rotation_degrees` · Чтение `get_rotation_degrees`

`rotation` этого узла в градусах вместо радиан.
**Примечание:** Это **не** свойство, доступное во вкладке инспектора.

<a id="entry-679edf22fb1210"></a>

### `rotation_edit_mode`

Тип `int` · Запись `set_rotation_edit_mode` · Чтение `get_rotation_edit_mode` · Перечисление `Node3D.RotationEditMode` · По умолчанию `0`

Как поворот и масштаб этого узла отображаются в доке инспектора.

<a id="entry-b55f606789cf9b"></a>

### `rotation_order`

Тип `int` · Запись `set_rotation_order` · Чтение `get_rotation_order` · Перечисление `EulerOrder` · По умолчанию `2`

Порядок вращения осей свойства `rotation`. В Godot углы Эйлера всегда используют внутренний порядок, то есть окончательная ориентация вычисляется путем вращения вокруг локальных осей в указанном порядке.

<a id="entry-7d84d7ce9fb83a"></a>

### `scale`

Тип `Vector3` · Запись `set_scale` · Чтение `get_scale` · По умолчанию `Vector3(1, 1, 1)`

Масштаб этого узла в локальном пространстве (относительно этого узла). Это значение получается из масштаба `basis`.
**Примечание:** Поведение некоторых типов 3D-узлов не зависит от этого свойства. К ним относятся [Light3D](type-Light3D.md), [Camera3D](type-Camera3D.md), [AudioStreamPlayer3D](type-AudioStreamPlayer3D.md) и другие.
**Предупреждение:** Компоненты масштаба должны быть либо все положительными, либо все отрицательными и **не** точно `0.0`. В противном случае будет невозможно получить масштаб из `basis`. Это может привести к потере предполагаемого масштаба при перезагрузке с диска и потенциально к другому нестабильному поведению.

<a id="entry-2ab7eb6bdd0440"></a>

### `top_level`

Тип `bool` · Запись `set_as_top_level` · Чтение `is_set_as_top_level` · По умолчанию `false`

Если `true`, узел не наследует свои преобразования от своего родителя. Таким образом, преобразования узлов будут только в глобальном пространстве, что также означает, что `global_transform` и `transform` будут идентичны.

<a id="entry-f0bebfaa0d43c8"></a>

### `transform`

Тип `Transform3D` · Запись `set_transform` · Чтение `get_transform` · По умолчанию `Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)`

Локальное преобразование этого узла в родительском пространстве (относительно родительского узла). Содержит и представляет `position`, `rotation` и `scale` этого узла.

<a id="entry-2b14cbf2ddff4f"></a>

### `visibility_parent`

Тип `NodePath` · Запись `set_visibility_parent` · Чтение `get_visibility_parent` · По умолчанию `NodePath("")`

Путь к родительскому узлу диапазона видимости для данного узла и его дочерних элементов. Родителем видимости должен быть [GeometryInstance3D](type-GeometryInstance3D.md).
Любой визуальный экземпляр будет видимым только если его родитель видимости (и все вышестоящие элементы в иерархии видимости) скрыты из-за приближения к камере ближе, чем указано в `GeometryInstance3D.visibility_range_begin`. Узлы, скрытые через свойство `Node3D.visible`, фактически исключаются из дерева зависимостей видимости, поэтому зависимые экземпляры не учитывают скрытый узел или его дочерние элементы.

<a id="entry-6e0f38fc1fae4b"></a>

### `visible`

Тип `bool` · Запись `set_visible` · Чтение `is_visible` · По умолчанию `true`

Если `true`, этот узел может быть видимым. Узел отображается только тогда, когда все его предки также видны. Это означает, что `is_visible_in_tree` должен возвращать `true`.

## Сигналы

<a id="entry-f87590c59f05de"></a>

### `visibility_changed()`

Выдается при изменении видимости этого узла (см. `visible` и `is_visible_in_tree`).
Этот сигнал выдается *после* связанного `NOTIFICATION_VISIBILITY_CHANGED` уведомления.

## Константы и перечисления

<a id="entry-de1b90fddf44c9"></a>

### `NOTIFICATION_TRANSFORM_CHANGED`

Значение `2000` · keywords `NOTIFICATION_GLOBAL_TRANSFORM_CHANGED`

Уведомление получено, когда `global_transform` этого узла изменяется, если `is_transform_notification_enabled` имеет значение `true`. См. также `set_notify_transform`.
**Примечание:** Большинство 3D-узлов, таких как [VisualInstance3D](type-VisualInstance3D.md) или [CollisionObject3D](type-CollisionObject3D.md), автоматически включают это для корректной работы.
**Примечание:** В редакторе узлы будут распространять это уведомление своим дочерним элементам, если присоединен гизмо (см. `add_gizmo`).

<a id="entry-8185034f25d93d"></a>

### `NOTIFICATION_ENTER_WORLD`

Значение `41`

Уведомление получено, когда этот узел зарегистрирован в новом [World3D](type-World3D.md) (см. `get_world_3d`).

<a id="entry-19ef6504c10a8b"></a>

### `NOTIFICATION_EXIT_WORLD`

Значение `42`

Уведомление получено, когда этот узел удаляется из текущего [World3D](type-World3D.md) (см. `get_world_3d`).
Это уведомление отправляется в обратном порядке.

<a id="entry-6038318353f188"></a>

### `NOTIFICATION_VISIBILITY_CHANGED`

Значение `43`

Уведомление получено, когда видимость этого узла изменяется (см. `visible` и `is_visible_in_tree`).
Это уведомление получено *до* связанного сигнала `visibility_changed`.

<a id="entry-1f2071a11685e3"></a>

### `NOTIFICATION_LOCAL_TRANSFORM_CHANGED`

Значение `44`

Уведомление получено, когда изменяется `transform` этого узла, если `is_local_transform_notification_enabled` равно `true`. Это не получено, когда изменяется `transform` родительского [Node3D](type-Node3D.md). См. также `set_notify_local_transform`.
**Примечание:** Некоторые 3D-узлы, такие как [CSGShape3D](type-CSGShape3D.md) или [CollisionShape3D](type-CollisionShape3D.md), автоматически включают это для правильной работы.

<a id="entry-f3eaafa3de572e"></a>

### `ROTATION_EDIT_MODE_EULER`

Значение `0` · Перечисление `RotationEditMode`

Вращение регулируется с помощью [Vector3](type-Vector3.md) в [углах Эйлера](https://en.wikipedia.org/wiki/Euler_angles). В Godot углы Эйлера всегда используют внутренний порядок, то есть вращение происходит вокруг локальных осей объекта.

<a id="entry-eb7f7b515de95d"></a>

### `ROTATION_EDIT_MODE_QUATERNION`

Значение `1` · Перечисление `RotationEditMode`

Вращение регулируется с помощью [Quaternion](type-Quaternion.md). Кватернионы позволяют избежать [блокировки кардана](../manual/tutorials/3d/using_transforms.html) и необходимости выбора порядка вращения, но они менее интуитивно понятны. Вращение с помощью кватернионов в основном аналогично вращению роторов в трехмерной геометрической алгебре, за исключением того, что числа обозначаются по-другому.

<a id="entry-1c23c9e72bfe7d"></a>

### `ROTATION_EDIT_MODE_BASIS`

Значение `2` · Перечисление `RotationEditMode`

Вращение редактируется с использованием [Basis](type-Basis.md). В этом режиме оси необработанного `basis` могут быть свободно изменены, но свойство `scale` недоступно.

## Дополнительные методы в дампе Windows

<a id="entry-0230f88278ae78"></a>

### `set_transform(local: Transform3D) → void`

[node_3d.cpp, строка 399](../source/scene/6bc692b96c9e74.html#f19)

Записывает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b1767acf69fa4"></a>

### `get_transform() → Transform3D`

[node_3d.cpp, строка 429](../source/scene/6bc692b96c9e74.html#f23)

Возвращает значение свойства `transform`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f261043263cec6"></a>

### `set_position(position: Vector3) → void`

[node_3d.cpp, строка 714](../source/scene/6bc692b96c9e74.html#f33)

Записывает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a1f26b27eb3e53"></a>

### `get_position() → Vector3`

[node_3d.cpp, строка 836](../source/scene/6bc692b96c9e74.html#f41)

Возвращает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-729bcad4e53984"></a>

### `set_rotation(euler_radians: Vector3) → void`

[node_3d.cpp, строка 796](../source/scene/6bc692b96c9e74.html#f38)

Записывает значение свойства `rotation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a3f6282d2f26c3"></a>

### `get_rotation() → Vector3`

[node_3d.cpp, строка 841](../source/scene/6bc692b96c9e74.html#f42)

Возвращает значение свойства `rotation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ca441665d02925"></a>

### `set_rotation_degrees(euler_degrees: Vector3) → void`

[node_3d.cpp, строка 813](../source/scene/6bc692b96c9e74.html#f39)

Записывает значение свойства `rotation_degrees`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-70178ecfe59794"></a>

### `get_rotation_degrees() → Vector3`

[node_3d.cpp, строка 850](../source/scene/6bc692b96c9e74.html#f43)

Возвращает значение свойства `rotation_degrees`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3d0a083a74d018"></a>

### `set_rotation_order(order: enum::EulerOrder) → void`

[node_3d.cpp, строка 760](../source/scene/6bc692b96c9e74.html#f36)

Записывает значение свойства `rotation_order`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0a37cc76a4cafa"></a>

### `get_rotation_order() → enum::EulerOrder`

[node_3d.cpp, строка 791](../source/scene/6bc692b96c9e74.html#f37)

Возвращает значение свойства `rotation_order`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a51f5c7e11a671"></a>

### `set_rotation_edit_mode(edit_mode: enum::Node3D.RotationEditMode) → void`

[node_3d.cpp, строка 724](../source/scene/6bc692b96c9e74.html#f34)

Записывает значение свойства `rotation_edit_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4669f0a7fdce33"></a>

### `get_rotation_edit_mode() → enum::Node3D.RotationEditMode`

[node_3d.cpp, строка 755](../source/scene/6bc692b96c9e74.html#f35)

Возвращает значение свойства `rotation_edit_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a135bd3bd1b1a9"></a>

### `set_scale(scale: Vector3) → void`

[node_3d.cpp, строка 819](../source/scene/6bc692b96c9e74.html#f40)

Записывает значение свойства `scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2fe970515d08f4"></a>

### `get_scale() → Vector3`

[node_3d.cpp, строка 856](../source/scene/6bc692b96c9e74.html#f44)

Возвращает значение свойства `scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e0acd496a544c0"></a>

### `set_quaternion(quaternion: Quaternion) → void`

[node_3d.cpp, строка 321](../source/scene/6bc692b96c9e74.html#f8)

Записывает значение свойства `quaternion`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f553d22c739436"></a>

### `get_quaternion() → Quaternion`

[node_3d.cpp, строка 416](../source/scene/6bc692b96c9e74.html#f21)

Возвращает значение свойства `quaternion`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f33355d70f8448"></a>

### `set_basis(basis: Basis) → void`

[node_3d.cpp, строка 316](../source/scene/6bc692b96c9e74.html#f7)

Записывает значение свойства `basis`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-94bfde1ade34eb"></a>

### `get_basis() → Basis`

[node_3d.cpp, строка 411](../source/scene/6bc692b96c9e74.html#f20)

Возвращает значение свойства `basis`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7a35629e722598"></a>

### `set_global_transform(global: Transform3D) → void`

[node_3d.cpp, строка 420](../source/scene/6bc692b96c9e74.html#f22)

Записывает значение свойства `global_transform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e1925d4bfb49eb"></a>

### `get_global_transform() → Transform3D`

[node_3d.cpp, строка 648](../source/scene/6bc692b96c9e74.html#f28)

Возвращает значение свойства `global_transform`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-de878597526547"></a>

### `set_global_position(position: Vector3) → void`

[node_3d.cpp, строка 351](../source/scene/6bc692b96c9e74.html#f11)

Записывает значение свойства `global_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3b4a2f387fc5cc"></a>

### `get_global_position() → Vector3`

[node_3d.cpp, строка 341](../source/scene/6bc692b96c9e74.html#f9)

Возвращает значение свойства `global_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1b445dc63e3ab2"></a>

### `set_global_basis(basis: Basis) → void`

[node_3d.cpp, строка 358](../source/scene/6bc692b96c9e74.html#f12)

Записывает значение свойства `global_basis`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8c6ed3529d5943"></a>

### `get_global_basis() → Basis`

[node_3d.cpp, строка 346](../source/scene/6bc692b96c9e74.html#f10)

Возвращает значение свойства `global_basis`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6c80ca1d1f3be5"></a>

### `set_global_rotation(euler_radians: Vector3) → void`

[node_3d.cpp, строка 376](../source/scene/6bc692b96c9e74.html#f15)

Записывает значение свойства `global_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-09409c8fefe0a9"></a>

### `get_global_rotation() → Vector3`

[node_3d.cpp, строка 365](../source/scene/6bc692b96c9e74.html#f13)

Возвращает значение свойства `global_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-896f453fee11db"></a>

### `set_global_rotation_degrees(euler_degrees: Vector3) → void`

[node_3d.cpp, строка 383](../source/scene/6bc692b96c9e74.html#f16)

Записывает значение свойства `global_rotation_degrees`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f4d80c041bf0c4"></a>

### `get_global_rotation_degrees() → Vector3`

[node_3d.cpp, строка 370](../source/scene/6bc692b96c9e74.html#f14)

Возвращает значение свойства `global_rotation_degrees`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-be8825693cbb45"></a>

### `set_as_top_level(enable: bool) → void`

[node_3d.cpp, строка 1051](../source/scene/6bc692b96c9e74.html#f61)

Записывает значение свойства `top_level`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a916d8249bb892"></a>

### `is_set_as_top_level() → bool`

[node_3d.cpp, строка 1077](../source/scene/6bc692b96c9e74.html#f63)

Возвращает значение свойства `top_level`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3e0d3338c32dea"></a>

### `set_visibility_parent(path: NodePath) → void`

[node_3d.cpp, строка 1344](../source/scene/6bc692b96c9e74.html#f95)

Записывает значение свойства `visibility_parent`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d822a9aab50ce7"></a>

### `get_visibility_parent() → NodePath`

[node_3d.cpp, строка 1352](../source/scene/6bc692b96c9e74.html#f96)

Возвращает значение свойства `visibility_parent`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a5982e8e3c6cfd"></a>

### `set_visible(visible: bool) → void`

[node_3d.cpp, строка 1120](../source/scene/6bc692b96c9e74.html#f68)

Записывает значение свойства `visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-925fb636226aab"></a>

### `is_visible() → bool`

[node_3d.cpp, строка 1134](../source/scene/6bc692b96c9e74.html#f69)

Возвращает значение свойства `visible`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/mono/glue/GodotSharp/GodotSharp/Compat.cs](../source/modules/6813521cedc1d0.html)
- [scene/3d/node_3d.cpp](../source/scene/6bc692b96c9e74.html)
- [scene/3d/node_3d.h](../source/scene/aad40ab9647106.html)
