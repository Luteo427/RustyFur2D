# PhysicsServer2DExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PhysicsServer2D](type-PhysicsServer2D.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsServer2DExtension.xml)

Предоставляет виртуальные методы, которые можно переопределить для создания пользовательских реализаций [PhysicsServer2D](type-PhysicsServer2D.md).

Этот класс расширяет [PhysicsServer2D](type-PhysicsServer2D.md), предоставляя дополнительные виртуальные методы, которые можно переопределить. Когда эти методы переопределяются, они будут вызываться вместо внутренних методов физического сервера.
Предназначено для использования с GDExtension для создания пользовательских реализаций [PhysicsServer2D](type-PhysicsServer2D.md).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-6b74ea0a81353c"></a>

### `_area_add_shape(area: RID, shape: RID, transform: Transform2D, disabled: bool) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.area_add_shape`.

<a id="entry-209d464bed7c55"></a>

### `_area_attach_canvas_instance_id(area: RID, id: int) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.area_attach_canvas_instance_id`.

<a id="entry-200223fb6cfeee"></a>

### `_area_attach_object_instance_id(area: RID, id: int) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.area_attach_object_instance_id`.

<a id="entry-631140c413183a"></a>

### `_area_clear_shapes(area: RID) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.area_clear_shapes`.

<a id="entry-9fce88d2be3c00"></a>

### `_area_create() → RID`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.area_create`.

<a id="entry-2761d7078142eb"></a>

### `_area_get_canvas_instance_id(area: RID) → int`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.area_get_canvas_instance_id`.

<a id="entry-f9270099aa0b56"></a>

### `_area_get_collision_layer(area: RID) → int`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.area_get_collision_layer`.

<a id="entry-124b4a2e64859f"></a>

### `_area_get_collision_mask(area: RID) → int`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.area_get_collision_mask`.

<a id="entry-7216abac8a1df5"></a>

### `_area_get_object_instance_id(area: RID) → int`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.area_get_object_instance_id`.

<a id="entry-51137ed691006a"></a>

### `_area_get_param(area: RID, param: int) → Variant`

Модификаторы `virtual required const`

Аргумент `param` · Перечисление `PhysicsServer2D.AreaParameter`

Переопределяемая версия `PhysicsServer2D.area_get_param`.

<a id="entry-ddced3cb3ef11d"></a>

### `_area_get_shape(area: RID, shape_idx: int) → RID`

Модификаторы `virtual required const`

Переопределяемая версия`PhysicsServer2D.area_get_shape`.

<a id="entry-ab29537233bd27"></a>

### `_area_get_shape_count(area: RID) → int`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.area_get_shape_count`.

<a id="entry-f37d123da2431f"></a>

### `_area_get_shape_transform(area: RID, shape_idx: int) → Transform2D`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.area_get_shape_transform`.

<a id="entry-e3dbb0aa37d6fa"></a>

### `_area_get_space(area: RID) → RID`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.area_get_space`.

<a id="entry-35e051643a41c7"></a>

### `_area_get_transform(area: RID) → Transform2D`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.area_get_transform`.

<a id="entry-736174ca898111"></a>

### `_area_remove_shape(area: RID, shape_idx: int) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.area_remove_shape`.

<a id="entry-111890893ca70b"></a>

### `_area_set_area_monitor_callback(area: RID, callback: Callable) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.area_set_area_monitor_callback`.

<a id="entry-550d97e188aa2b"></a>

### `_area_set_collision_layer(area: RID, layer: int) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.area_set_collision_layer`.

<a id="entry-122b33c4c7dc17"></a>

### `_area_set_collision_mask(area: RID, mask: int) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.area_set_collision_mask`.

<a id="entry-99f4b1b4e24f85"></a>

### `_area_set_monitor_callback(area: RID, callback: Callable) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.area_set_monitor_callback`.

<a id="entry-fd827e8f66a985"></a>

### `_area_set_monitorable(area: RID, monitorable: bool) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.area_set_monitorable`.

<a id="entry-4a083cb8f41c46"></a>

### `_area_set_param(area: RID, param: int, value: Variant) → void`

Модификаторы `virtual required`

Аргумент `param` · Перечисление `PhysicsServer2D.AreaParameter`

Переопределяемая версия `PhysicsServer2D.area_set_param`.

<a id="entry-39c0ab525a52d3"></a>

### `_area_set_pickable(area: RID, pickable: bool) → void`

Модификаторы `virtual required`

Если установлено значение `true`, позволяет области с заданным [RID](type-RID.md) обнаруживать ввод мыши, когда курсор мыши наведен на нее.
Переопределяемая версия внутреннего метода `area_set_pickable` [PhysicsServer2D](type-PhysicsServer2D.md). Соответствует `CollisionObject2D.input_pickable`.

<a id="entry-784cf4271e78ba"></a>

### `_area_set_shape(area: RID, shape_idx: int, shape: RID) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.area_set_shape`.

<a id="entry-1527ac4380562c"></a>

### `_area_set_shape_disabled(area: RID, shape_idx: int, disabled: bool) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.area_set_shape_disabled`.

<a id="entry-6ccfd2464ee372"></a>

### `_area_set_shape_transform(area: RID, shape_idx: int, transform: Transform2D) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.area_set_shape_transform`.

<a id="entry-cd385b5325b5cb"></a>

### `_area_set_space(area: RID, space: RID) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.area_set_space`.

<a id="entry-83c4769624d354"></a>

### `_area_set_transform(area: RID, transform: Transform2D) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.area_set_transform`.

<a id="entry-0ab24ba7da6ccf"></a>

### `_body_add_collision_exception(body: RID, excepted_body: RID) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_add_collision_exception`.

<a id="entry-7b5b2caef13aa8"></a>

### `_body_add_constant_central_force(body: RID, force: Vector2) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_add_constant_central_force`.

<a id="entry-e9e9ae4ccd526d"></a>

### `_body_add_constant_force(body: RID, force: Vector2, position: Vector2) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_add_constant_force`.

<a id="entry-872da8065554b5"></a>

### `_body_add_constant_torque(body: RID, torque: float) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_add_constant_torque`.

<a id="entry-079d33a93ab7c6"></a>

### `_body_add_shape(body: RID, shape: RID, transform: Transform2D, disabled: bool) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_add_shape`.

<a id="entry-aba460cb37c375"></a>

### `_body_apply_central_force(body: RID, force: Vector2) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_apply_central_force`.

<a id="entry-066b6d6c91cd45"></a>

### `_body_apply_central_impulse(body: RID, impulse: Vector2) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_apply_central_impulse`.

<a id="entry-0d0896ec96aedc"></a>

### `_body_apply_force(body: RID, force: Vector2, position: Vector2) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_apply_force`.

<a id="entry-a67683158bf93f"></a>

### `_body_apply_impulse(body: RID, impulse: Vector2, position: Vector2) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_apply_impulse`.

<a id="entry-2c63ad2d7dd687"></a>

### `_body_apply_torque(body: RID, torque: float) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_apply_torque`.

<a id="entry-7573ea62ba1d2a"></a>

### `_body_apply_torque_impulse(body: RID, impulse: float) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_apply_torque_impulse`.

<a id="entry-62355d6e25299c"></a>

### `_body_attach_canvas_instance_id(body: RID, id: int) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_attach_canvas_instance_id`.

<a id="entry-39693edd2aaeaa"></a>

### `_body_attach_object_instance_id(body: RID, id: int) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_attach_object_instance_id`.

<a id="entry-348903cf81ab1f"></a>

### `_body_clear_shapes(body: RID) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_clear_shapes`.

<a id="entry-451f9ced1405a0"></a>

### `_body_collide_shape(body: RID, body_shape: int, shape: RID, shape_xform: Transform2D, motion: Vector2, r_results: void*, result_max: int, r_result_count: int32_t*) → bool`

Модификаторы `virtual required`

При наличии `body`, `shape` и их соответствующих параметров этот метод должен возвращать `true`, если произойдет столкновение между ними, с дополнительными подробностями, передаваемыми в `r_results`.
Переопределяемая версия внутреннего метода `shape_collide` из [PhysicsServer2D](type-PhysicsServer2D.md). Соответствует `PhysicsDirectSpaceState2D.collide_shape`.

<a id="entry-d9c1ee6c847073"></a>

### `_body_create() → RID`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_create`.

<a id="entry-952b0aa6bf1962"></a>

### `_body_get_canvas_instance_id(body: RID) → int`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.body_get_canvas_instance_id`.

<a id="entry-d8b304c85f09cb"></a>

### `_body_get_collision_exceptions(body: RID) → RID[]`

Модификаторы `virtual required const`

Возвращает [RID](type-RID.md) всех тел, добавленных как исключения столкновений для заданного `body`. См. также `_body_add_collision_exception` и `_body_remove_collision_exception`.
Переопределяемая версия внутреннего метода `body_get_collision_exceptions` [PhysicsServer2D](type-PhysicsServer2D.md). Соответствует `PhysicsBody2D.get_collision_exceptions`.

<a id="entry-bdc96ec3f4d5c2"></a>

### `_body_get_collision_layer(body: RID) → int`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.body_get_collision_layer`.

<a id="entry-646c32ffdc6fae"></a>

### `_body_get_collision_mask(body: RID) → int`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.body_get_collision_mask`.

<a id="entry-56f0ac99f2717e"></a>

### `_body_get_collision_priority(body: RID) → float`

Модификаторы `virtual required const`

Это действительно - Переопределяемая версия `PhysicsServer2D.body_get_collision_priority`.

<a id="entry-8d1a746de1f496"></a>

### `_body_get_constant_force(body: RID) → Vector2`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.body_get_constant_force`.

<a id="entry-899a1bc6e71b75"></a>

### `_body_get_constant_torque(body: RID) → float`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.body_get_constant_torque`.

<a id="entry-c7617f38c908d3"></a>

### `_body_get_contacts_reported_depth_threshold(body: RID) → float`

Модификаторы `virtual required const`

Переопределяемая версия внутреннего метода `body_get_contacts_reported_depth_threshold` [PhysicsServer2D](type-PhysicsServer2D.md).
**Примечание:** Этот метод в настоящее время не используется в стандартной реализации физики Godot.

<a id="entry-2e2c833925ea2f"></a>

### `_body_get_continuous_collision_detection_mode(body: RID) → int`

Модификаторы `virtual required const`

Перечисление результата `PhysicsServer2D.CCDMode`

Переопределяемая версия `PhysicsServer2D.body_get_continuous_collision_detection_mode`.

<a id="entry-6d874129366f82"></a>

### `_body_get_direct_state(body: RID) → PhysicsDirectBodyState2D`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_get_direct_state`.

<a id="entry-6aef3ecd08d8cc"></a>

### `_body_get_max_contacts_reported(body: RID) → int`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.body_get_max_contacts_reported`.

<a id="entry-db04d060729e6f"></a>

### `_body_get_mode(body: RID) → int`

Модификаторы `virtual required const`

Перечисление результата `PhysicsServer2D.BodyMode`

Переопределяемая версия `PhysicsServer2D.body_get_mode`.

<a id="entry-f54abc421dafd4"></a>

### `_body_get_object_instance_id(body: RID) → int`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.body_get_object_instance_id`.

<a id="entry-4d687036cd6bc1"></a>

### `_body_get_param(body: RID, param: int) → Variant`

Модификаторы `virtual required const`

Аргумент `param` · Перечисление `PhysicsServer2D.BodyParameter`

Переопределяемая версия `PhysicsServer2D.body_get_param`.

<a id="entry-c28ebcf267be14"></a>

### `_body_get_shape(body: RID, shape_idx: int) → RID`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.body_get_shape`.

<a id="entry-54fb0a6a6a05c3"></a>

### `_body_get_shape_count(body: RID) → int`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.body_get_shape_count`.

<a id="entry-f97ed3f9d72318"></a>

### `_body_get_shape_transform(body: RID, shape_idx: int) → Transform2D`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.body_get_shape_transform`.

<a id="entry-db310edbe3d29b"></a>

### `_body_get_space(body: RID) → RID`

Модификаторы `virtual required const`

Переопределяемая версияf `PhysicsServer2D.body_get_space`.

<a id="entry-b561f1d74810ad"></a>

### `_body_get_state(body: RID, state: int) → Variant`

Модификаторы `virtual required const`

Аргумент `state` · Перечисление `PhysicsServer2D.BodyState`

Переопределяемая версия `PhysicsServer2D.body_get_state`.

<a id="entry-678c6d34b7e2cd"></a>

### `_body_is_omitting_force_integration(body: RID) → bool`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.body_is_omitting_force_integration`.

<a id="entry-0d3c2950b54308"></a>

### `_body_remove_collision_exception(body: RID, excepted_body: RID) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_remove_collision_exception`.

<a id="entry-cb7f85892cf4df"></a>

### `_body_remove_shape(body: RID, shape_idx: int) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_remove_shape`.

<a id="entry-8e846fb3efa36e"></a>

### `_body_reset_mass_properties(body: RID) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_reset_mass_properties`.

<a id="entry-5bb20e58ef6692"></a>

### `_body_set_axis_velocity(body: RID, axis_velocity: Vector2) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_set_axis_velocity`.

<a id="entry-7a482952a843ac"></a>

### `_body_set_collision_layer(body: RID, layer: int) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_set_collision_layer`.

<a id="entry-574f41fe7e2db3"></a>

### `_body_set_collision_mask(body: RID, mask: int) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_set_collision_mask`.

<a id="entry-4c5563ef184c03"></a>

### `_body_set_collision_priority(body: RID, priority: float) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_set_collision_priority`.

<a id="entry-289aa73369e194"></a>

### `_body_set_constant_force(body: RID, force: Vector2) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_set_constant_force`.

<a id="entry-5fa78efa656da2"></a>

### `_body_set_constant_torque(body: RID, torque: float) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_set_constant_torque`.

<a id="entry-af0a01b8a81968"></a>

### `_body_set_contacts_reported_depth_threshold(body: RID, threshold: float) → void`

Модификаторы `virtual required`

Переопределяемая версия внутреннего метода `body_set_contacts_reported_depth_threshold` [PhysicsServer2D](type-PhysicsServer2D.md).
**Примечание:** Этот метод в настоящее время не используется в стандартной реализации физики Godot.

<a id="entry-c7afeb0d41b09d"></a>

### `_body_set_continuous_collision_detection_mode(body: RID, mode: int) → void`

Модификаторы `virtual required`

Аргумент `mode` · Перечисление `PhysicsServer2D.CCDMode`

Переопределяемая версия `PhysicsServer2D.body_set_continuous_collision_detection_mode`.

<a id="entry-a41d904eca9302"></a>

### `_body_set_force_integration_callback(body: RID, callable: Callable, userdata: Variant) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_set_force_integration_callback`.

<a id="entry-6b8cc902a25149"></a>

### `_body_set_max_contacts_reported(body: RID, amount: int) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_set_max_contacts_reported`.

<a id="entry-931002618426c0"></a>

### `_body_set_mode(body: RID, mode: int) → void`

Модификаторы `virtual required`

Аргумент `mode` · Перечисление `PhysicsServer2D.BodyMode`

Переопределяемая версия `PhysicsServer2D.body_set_mode`.

<a id="entry-de31c45a3c1da8"></a>

### `_body_set_omit_force_integration(body: RID, enable: bool) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_set_omit_force_integration`.

<a id="entry-a29feaf23b3583"></a>

### `_body_set_param(body: RID, param: int, value: Variant) → void`

Модификаторы `virtual required`

Аргумент `param` · Перечисление `PhysicsServer2D.BodyParameter`

Переопределяемая версия `PhysicsServer2D.body_set_param`.

<a id="entry-30c6c0f1841286"></a>

### `_body_set_pickable(body: RID, pickable: bool) → void`

Модификаторы `virtual required`

Если установлено значение `true`, позволяет телу с заданным [RID](type-RID.md) обнаруживать ввод мыши, когда курсор мыши наведен на него.
Переопределяемая версия внутреннего метода `body_set_pickable` [PhysicsServer2D](type-PhysicsServer2D.md). Соответствует `CollisionObject2D.input_pickable`.

<a id="entry-0382e7f363b01b"></a>

### `_body_set_shape(body: RID, shape_idx: int, shape: RID) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_set_shape`.

<a id="entry-eb738b7e0b69d7"></a>

### `_body_set_shape_as_one_way_collision(body: RID, shape_idx: int, enable: bool, margin: float, direction: Vector2) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_set_shape_as_one_way_collision`.

<a id="entry-4e5a47ac0f0807"></a>

### `_body_set_shape_disabled(body: RID, shape_idx: int, disabled: bool) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_set_shape_disabled`.

<a id="entry-3b5d494cedb315"></a>

### `_body_set_shape_transform(body: RID, shape_idx: int, transform: Transform2D) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_set_shape_transform`.

<a id="entry-69d72111b394fe"></a>

### `_body_set_space(body: RID, space: RID) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.body_set_space`.

<a id="entry-85e87430d34b07"></a>

### `_body_set_state(body: RID, state: int, value: Variant) → void`

Модификаторы `virtual required`

Аргумент `state` · Перечисление `PhysicsServer2D.BodyState`

Переопределяемая версия `PhysicsServer2D.body_set_state`.

<a id="entry-b0fc07b4471a36"></a>

### `_body_set_state_sync_callback(body: RID, callable: Callable) → void`

Модификаторы `virtual required`

Назначает `body` для вызова указанного `callable` во время фазы синхронизации цикла, перед вызовом `_step`. См. также `_sync`.
Переопределяемая версия `PhysicsServer2D.body_set_state_sync_callback`.

<a id="entry-9adf43aa4c3262"></a>

### `_body_test_motion(body: RID, from: Transform2D, motion: Vector2, margin: float, collide_separation_ray: bool, recovery_as_collision: bool, r_result: PhysicsServer2DExtensionMotionResult*) → bool`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.body_test_motion`. В отличие от открытой реализации, этот метод не получает все аргументы внутри [PhysicsTestMotionParameters2D](type-PhysicsTestMotionParameters2D.md).

<a id="entry-cb4157d5e5656b"></a>

### `_capsule_shape_create() → RID`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.capsule_shape_create`.

<a id="entry-432988d7e130c8"></a>

### `_circle_shape_create() → RID`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.circle_shape_create`.

<a id="entry-178d290d9c524e"></a>

### `_concave_polygon_shape_create() → RID`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.concave_polygon_shape_create`.

<a id="entry-707fdb8e8067fe"></a>

### `_convex_polygon_shape_create() → RID`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.convex_polygon_shape_create`.

<a id="entry-9e598325bd3c3d"></a>

### `_damped_spring_joint_get_param(joint: RID, param: int) → float`

Модификаторы `virtual required const`

Аргумент `param` · Перечисление `PhysicsServer2D.DampedSpringParam`

Переопределяемая версия `PhysicsServer2D.damped_spring_joint_get_param`.

<a id="entry-d1a5b6cd5aa5b6"></a>

### `_damped_spring_joint_set_param(joint: RID, param: int, value: float) → void`

Модификаторы `virtual required`

Аргумент `param` · Перечисление `PhysicsServer2D.DampedSpringParam`

Переопределяемая версия `PhysicsServer2D.damped_spring_joint_set_param`.

<a id="entry-f8da6da1ec18fc"></a>

### `_end_sync() → void`

Модификаторы `virtual required`

Вызывается для указания того, что физический сервер прекратил синхронизацию. Он находится в фазе итерации/физики цикла и может получить доступ к физическим объектам, даже если запущен в отдельном потоке. См. также `_sync`.
Переопределяемая версия внутреннего метода `end_sync` [PhysicsServer2D](type-PhysicsServer2D.md).

<a id="entry-4205500be53016"></a>

### `_finish() → void`

Модификаторы `virtual required`

Вызывается, когда основной цикл завершается для выключения физического сервера. См. также `MainLoop._finalize` и `_init`.
Переопределяемая версия внутреннего метода `finish` [PhysicsServer2D](type-PhysicsServer2D.md).

<a id="entry-bbb15cbd706bad"></a>

### `_flush_queries() → void`

Модификаторы `virtual required`

Вызывается каждый шаг физики перед `_step` для обработки всех оставшихся запросов.
Переопределяемая версия внутреннего метода `flush_queries` [PhysicsServer2D](type-PhysicsServer2D.md).

<a id="entry-af8c88dbcd67e4"></a>

### `_free_rid(rid: RID) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.free_rid`.

<a id="entry-8281572f052979"></a>

### `_get_process_info(process_info: int) → int`

Модификаторы `virtual required`

Аргумент `process_info` · Перечисление `PhysicsServer2D.ProcessInfo`

Переопределяемая версия `PhysicsServer2D.get_process_info`.

<a id="entry-6d2b635d49398d"></a>

### `_init() → void`

Модификаторы `virtual required`

Вызывается при инициализации основного цикла и создает новый экземпляр этого физического сервера. См. также `MainLoop._initialize` и `_finish`.
Переопределяемая версия внутреннего метода `init` [PhysicsServer2D](type-PhysicsServer2D.md).

<a id="entry-795898c42498d8"></a>

### `_is_flushing_queries() → bool`

Модификаторы `virtual required const`

Переопределяемый метод, который должен возвращать `true`, когда физический сервер обрабатывает запросы. См. также `_flush_queries`.
Переопределяемая версия внутреннего метода `is_flushing_queries` [PhysicsServer2D](type-PhysicsServer2D.md).

<a id="entry-12c07fd91ba95c"></a>

### `_joint_clear(joint: RID) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.joint_clear`.

<a id="entry-9f38b4c58b8492"></a>

### `_joint_create() → RID`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.joint_create`.

<a id="entry-e78e3c9bb0fc31"></a>

### `_joint_disable_collisions_between_bodies(joint: RID, disable: bool) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.joint_disable_collisions_between_bodies`.

<a id="entry-8fa4cb95091e43"></a>

### `_joint_get_param(joint: RID, param: int) → float`

Модификаторы `virtual required const`

Аргумент `param` · Перечисление `PhysicsServer2D.JointParam`

Переопределяемая версия `PhysicsServer2D.joint_get_param`.

<a id="entry-b29664ababaf5b"></a>

### `_joint_get_type(joint: RID) → int`

Модификаторы `virtual required const`

Перечисление результата `PhysicsServer2D.JointType`

Переопределяемая версия `PhysicsServer2D.joint_get_type`.

<a id="entry-451eccc9f7bfe6"></a>

### `_joint_is_disabled_collisions_between_bodies(joint: RID) → bool`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.joint_is_disabled_collisions_between_bodies`.

<a id="entry-293c17f96c6be2"></a>

### `_joint_make_damped_spring(joint: RID, anchor_a: Vector2, anchor_b: Vector2, body_a: RID, body_b: RID) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.joint_make_damped_spring`.

<a id="entry-18be478d22cf5f"></a>

### `_joint_make_groove(joint: RID, a_groove1: Vector2, a_groove2: Vector2, b_anchor: Vector2, body_a: RID, body_b: RID) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.joint_make_groove`.

<a id="entry-12973efd7f50b6"></a>

### `_joint_make_pin(joint: RID, anchor: Vector2, body_a: RID, body_b: RID) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.joint_make_pin`.

<a id="entry-60a5faf23d2d4e"></a>

### `_joint_set_param(joint: RID, param: int, value: float) → void`

Модификаторы `virtual required`

Аргумент `param` · Перечисление `PhysicsServer2D.JointParam`

Переопределяемая версия `PhysicsServer2D.joint_set_param`.

<a id="entry-c3df13a51c4bfa"></a>

### `_pin_joint_get_flag(joint: RID, flag: int) → bool`

Модификаторы `virtual required const`

Аргумент `flag` · Перечисление `PhysicsServer2D.PinJointFlag`

Переопределяемая версия `PhysicsServer2D.pin_joint_get_flag`.

<a id="entry-3d8476ec2122bf"></a>

### `_pin_joint_get_param(joint: RID, param: int) → float`

Модификаторы `virtual required const`

Аргумент `param` · Перечисление `PhysicsServer2D.PinJointParam`

Переопределяемая версия `PhysicsServer2D.pin_joint_get_param`.

<a id="entry-7a2b69859673b5"></a>

### `_pin_joint_set_flag(joint: RID, flag: int, enabled: bool) → void`

Модификаторы `virtual required`

Аргумент `flag` · Перечисление `PhysicsServer2D.PinJointFlag`

Переопределяемая версия `PhysicsServer2D.pin_joint_set_flag`.

<a id="entry-62251a8b9d1b4b"></a>

### `_pin_joint_set_param(joint: RID, param: int, value: float) → void`

Модификаторы `virtual required`

Аргумент `param` · Перечисление `PhysicsServer2D.PinJointParam`

Переопределяемая версия `PhysicsServer2D.pin_joint_set_param`.

<a id="entry-7d55eddeff3947"></a>

### `_rectangle_shape_create() → RID`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.rectangle_shape_create`.

<a id="entry-9feea4a14ba657"></a>

### `_segment_shape_create() → RID`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.segment_shape_create`.

<a id="entry-4b3a34a8824a12"></a>

### `_separation_ray_shape_create() → RID`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.separation_ray_shape_create`.

<a id="entry-696f4d705e915d"></a>

### `_set_active(active: bool) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.set_active`.

<a id="entry-171c4d3d8a2261"></a>

### `_shape_collide(shape_A: RID, xform_A: Transform2D, motion_A: Vector2, shape_B: RID, xform_B: Transform2D, motion_B: Vector2, r_results: void*, result_max: int, r_result_count: int32_t*) → bool`

Модификаторы `virtual required`

При наличии двух фигур и их параметров метод должен возвращать `true`, если произойдет столкновение между ними, с дополнительными сведениями, переданными в `r_results`.
Переопределяемая версия внутреннего метода `shape_collide` из [PhysicsServer2D](type-PhysicsServer2D.md). Соответствует `PhysicsDirectSpaceState2D.collide_shape`.

<a id="entry-48e2a33e28d0a9"></a>

### `_shape_get_custom_solver_bias(shape: RID) → float`

Модификаторы `virtual required const`

Должен возвращать пользовательское смещение решателя заданной `shape`, которое определяет, насколько тела вынуждены разделяться при контакте, когда задействована эта форма.
Переопределяемая версия внутреннего метода `shape_get_custom_solver_bias` [PhysicsServer2D](type-PhysicsServer2D.md). Соответствует `Shape2D.custom_solver_bias`.

<a id="entry-90f95d45a196b9"></a>

### `_shape_get_data(shape: RID) → Variant`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.shape_get_data`.

<a id="entry-b6277086974ee5"></a>

### `_shape_get_type(shape: RID) → int`

Модификаторы `virtual required const`

Перечисление результата `PhysicsServer2D.ShapeType`

Переопределяемая версия `PhysicsServer2D.shape_get_type`.

<a id="entry-bf373082cb1fa6"></a>

### `_shape_set_custom_solver_bias(shape: RID, bias: float) → void`

Модификаторы `virtual required`

Следует задать смещение пользовательского решателя для заданного `shape`. Он определяет, насколько тела вынуждены разделяться при контакте.
Переопределяемая версия внутреннего метода `shape_get_custom_solver_bias` [PhysicsServer2D](type-PhysicsServer2D.md). Соответствует `Shape2D.custom_solver_bias`.

<a id="entry-ab02e30287788b"></a>

### `_shape_set_data(shape: RID, data: Variant) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.shape_set_data`.

<a id="entry-e25768c7ca2aa8"></a>

### `_space_create() → RID`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.space_create`.

<a id="entry-fbc9877dc30790"></a>

### `_space_get_contact_count(space: RID) → int`

Модификаторы `virtual required const`

Должен возвращать количество контактов, произошедших во время последнего шага физики в заданном `space`. См. также `_space_get_contacts` и `_space_set_debug_contacts`.
Переопределяемая версия внутреннего метода `space_get_contact_count` [PhysicsServer2D](type-PhysicsServer2D.md).

<a id="entry-3b7f553def8b36"></a>

### `_space_get_contacts(space: RID) → PackedVector2Array`

Модификаторы `virtual required const`

Должны возвращать позиции всех контактов, которые произошли во время последнего шага физики в заданном `space`. См. также [method_space_get_contact_count] и [method_space_set_debug_contacts].
Переопределяемая версия внутреннего метода `space_get_contacts` [PhysicsServer2D](type-PhysicsServer2D.md).

<a id="entry-14fff9d5f3a501"></a>

### `_space_get_direct_state(space: RID) → PhysicsDirectSpaceState2D`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.space_get_direct_state`.

<a id="entry-0ccb32b17a9797"></a>

### `_space_get_param(space: RID, param: int) → float`

Модификаторы `virtual required const`

Аргумент `param` · Перечисление `PhysicsServer2D.SpaceParameter`

Переопределяемая версия `PhysicsServer2D.space_get_param`.

<a id="entry-847b81806ce146"></a>

### `_space_is_active(space: RID) → bool`

Модификаторы `virtual required const`

Переопределяемая версия `PhysicsServer2D.space_is_active`.

<a id="entry-6cb39f685717b3"></a>

### `_space_set_active(space: RID, active: bool) → void`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.space_set_active`.

<a id="entry-3b6d7d541bc209"></a>

### `_space_set_debug_contacts(space: RID, max_contacts: int) → void`

Модификаторы `virtual required`

Используется внутренне, чтобы разрешить данному `space` хранить точки контакта, до `max_contacts`. Это автоматически устанавливается для основного пространства [World2D](type-World2D.md), когда `SceneTree.debug_collisions_hint` имеет значение `true`, или путем проверки "Visible Collision Shapes" в редакторе. Работает только в отладочных сборках.
Переопределяемая версия внутреннего метода `space_set_debug_contacts` [PhysicsServer2D](type-PhysicsServer2D.md).

<a id="entry-9b7570686c06ea"></a>

### `_space_set_param(space: RID, param: int, value: float) → void`

Модификаторы `virtual required`

Аргумент `param` · Перечисление `PhysicsServer2D.SpaceParameter`

Переопределяемая версия `PhysicsServer2D.space_set_param`.

<a id="entry-dbd207638235a5"></a>

### `_step(step: float) → void`

Модификаторы `virtual required`

Вызывается каждый шаг физики для обработки моделирования физики. `step` — это время, прошедшее с момента последнего шага физики, в секундах. Обычно оно совпадает со значением, возвращаемым `Node.get_physics_process_delta_time`.
Переопределяемая версия внутреннего метода `step` [PhysicsServer2D](type-PhysicsServer2D.md).

<a id="entry-66583dcc9fae9d"></a>

### `_sync() → void`

Модификаторы `virtual required`

Вызывается для указания того, что физический сервер синхронизируется и не может получить доступ к физическим состояниям, если работает в отдельном потоке. См. также `_end_sync`.
Переопределяемая версия внутреннего метода `sync` [PhysicsServer2D](type-PhysicsServer2D.md).

<a id="entry-3eb4dc9362229a"></a>

### `_world_boundary_shape_create() → RID`

Модификаторы `virtual required`

Переопределяемая версия `PhysicsServer2D.world_boundary_shape_create`.

<a id="entry-824234bcb3b733"></a>

### `body_test_motion_is_excluding_body(body: RID) → bool`

[physics_server_2d_extension.cpp, строка 129](../source/servers/a3395704f0c81a.html#f5)

Модификаторы `const`

Возвращает `true`, если тело с указанным [RID](type-RID.md) исключается из `_body_test_motion`. См. также `Object.get_instance_id`.

<a id="entry-672e86e4f7a963"></a>

### `body_test_motion_is_excluding_object(object: int) → bool`

[physics_server_2d_extension.cpp, строка 133](../source/servers/a3395704f0c81a.html#f6)

Модификаторы `const`

Возвращает `true`, если объект с указанным идентификатором экземпляра исключается из `_body_test_motion`. См. также `Object.get_instance_id`.

## Реализация в исходниках

- [servers/physics_2d/physics_server_2d_extension.cpp](../source/servers/a3395704f0c81a.html)
- [servers/physics_2d/physics_server_2d_extension.h](../source/servers/56d851b70b7ea5.html)
