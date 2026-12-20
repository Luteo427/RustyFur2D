# PhysicsServer3DExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PhysicsServer3D](type-PhysicsServer3D.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsServer3DExtension.xml)

Предоставляет виртуальные методы, которые можно переопределить для создания пользовательских реализаций [PhysicsServer3D](type-PhysicsServer3D.md).

Этот класс расширяет [PhysicsServer3D](type-PhysicsServer3D.md), предоставляя дополнительные виртуальные методы, которые можно переопределить. Когда эти методы переопределяются, они будут вызываться вместо внутренних методов физического сервера.
Предназначено для использования с GDExtension для создания пользовательских реализаций [PhysicsServer3D](type-PhysicsServer3D.md).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-1a6149c3fd0fed"></a>

### `_area_add_shape(area: RID, shape: RID, transform: Transform3D, disabled: bool) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.area_add_shape`. Контракт базового метода приведён ниже.

Добавляет форму к области вместе с матрицей преобразования. Формы обычно ссылаются по индексу, поэтому следует отслеживать, какая форма имеет заданный индекс.

<a id="entry-200223fb6cfeee"></a>

### `_area_attach_object_instance_id(area: RID, id: int) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.area_attach_object_instance_id`. Контракт базового метода приведён ниже.

Назначает область потомку [Object](type-Object.md), чтобы она могла существовать в дереве узлов.

<a id="entry-631140c413183a"></a>

### `_area_clear_shapes(area: RID) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.area_clear_shapes`. Контракт базового метода приведён ниже.

Удаляет все фигуры из области. Фигуры не удаляются, поэтому их можно переназначить позже.

<a id="entry-9fce88d2be3c00"></a>

### `_area_create() → RID`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.area_create`. Контракт базового метода приведён ниже.

Создает объект 3D-области на физическом сервере и возвращает [RID](type-RID.md), который его идентифицирует. Настройки по умолчанию для созданной области включают слой столкновений и маску, установленные на `1`, и `monitorable`, установленные на `false`.
Используйте `area_add_shape`, чтобы добавить к нему формы, используйте `area_set_transform`, чтобы задать его преобразование, и используйте `area_set_space`, чтобы добавить область в пространство. Если вы хотите, чтобы область была обнаруживаемой, используйте `area_set_monitorable`.

<a id="entry-f9270099aa0b56"></a>

### `_area_get_collision_layer(area: RID) → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.area_get_collision_layer`. Контракт базового метода приведён ниже.

Возвращает физический слой или слои, к которым принадлежит область.

<a id="entry-124b4a2e64859f"></a>

### `_area_get_collision_mask(area: RID) → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.area_get_collision_mask`. Контракт базового метода приведён ниже.

Возвращает физический слой или слои, с которыми может контактировать область.

<a id="entry-7216abac8a1df5"></a>

### `_area_get_object_instance_id(area: RID) → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.area_get_object_instance_id`. Контракт базового метода приведён ниже.

Получает идентификатор экземпляра объекта, которому назначена область.

<a id="entry-51137ed691006a"></a>

### `_area_get_param(area: RID, param: int) → Variant`

Модификаторы `virtual required const`

Аргумент `param` · Перечисление `PhysicsServer3D.AreaParameter`

Обработчик операции `PhysicsServer3D.area_get_param`. Контракт базового метода приведён ниже.

Возвращает значение параметра области. Список доступных параметров находится в константах `AreaParameter`.

<a id="entry-ddced3cb3ef11d"></a>

### `_area_get_shape(area: RID, shape_idx: int) → RID`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.area_get_shape`. Контракт базового метода приведён ниже.

Возвращает [RID](type-RID.md) n-й формы области.

<a id="entry-ab29537233bd27"></a>

### `_area_get_shape_count(area: RID) → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.area_get_shape_count`. Контракт базового метода приведён ниже.

Возвращает количество фигур, назначенных области.

<a id="entry-d13ca99f43a812"></a>

### `_area_get_shape_transform(area: RID, shape_idx: int) → Transform3D`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.area_get_shape_transform`. Контракт базового метода приведён ниже.

Возвращает матрицу преобразования фигуры внутри области.

<a id="entry-e3dbb0aa37d6fa"></a>

### `_area_get_space(area: RID) → RID`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.area_get_space`. Контракт базового метода приведён ниже.

Возвращает пространство, назначенное области.

<a id="entry-92e608b04dda52"></a>

### `_area_get_transform(area: RID) → Transform3D`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.area_get_transform`. Контракт базового метода приведён ниже.

Возвращает матрицу преобразования для области.

<a id="entry-736174ca898111"></a>

### `_area_remove_shape(area: RID, shape_idx: int) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.area_remove_shape`. Контракт базового метода приведён ниже.

Удаляет фигуру из области. Она не удаляет фигуру, поэтому ее можно назначить повторно позже.

<a id="entry-111890893ca70b"></a>

### `_area_set_area_monitor_callback(area: RID, callback: Callable) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.area_set_area_monitor_callback`. Контракт базового метода приведён ниже.

Устанавливает обратный вызов монитора области. Этот обратный вызов будет вызван, когда любая другая (форма) области входит или выходит из (формы) заданной области, и должен принимать следующие пять параметров:
1. целое число `status`: либо `AREA_BODY_ADDED` или `AREA_BODY_REMOVED` в зависимости от того, вошла или вышла из области форма другой области,
2. [RID](type-RID.md) `area_rid`: [RID](type-RID.md) другой области, которая вошла или вышла из области,
3. целое число `instance_id`: `ObjectID`, прикрепленный к другой области,
4. целое число `area_shape_idx`: индекс формы другой области, которая вошла или вышла из области,
5. целое число `self_shape_idx`: индекс формы области, в которую вошла или вышла другая область.
Подсчитывая (или отслеживая) входящие и выходящие фигуры, можно определить, входит ли область (со всеми ее фигурами) в первый раз или выходит в последний раз.

<a id="entry-550d97e188aa2b"></a>

### `_area_set_collision_layer(area: RID, layer: int) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.area_set_collision_layer`. Контракт базового метода приведён ниже.

Назначает область одному или нескольким физическим слоям.

<a id="entry-122b33c4c7dc17"></a>

### `_area_set_collision_mask(area: RID, mask: int) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.area_set_collision_mask`. Контракт базового метода приведён ниже.

Устанавливает, какие физические слои будет отслеживать область.

<a id="entry-99f4b1b4e24f85"></a>

### `_area_set_monitor_callback(area: RID, callback: Callable) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.area_set_monitor_callback`. Контракт базового метода приведён ниже.

Устанавливает обратный вызов монитора тела области. Этот обратный вызов будет вызван, когда любое другое (форма) тело входит или выходит (форма) из заданной области, и должен принимать следующие пять параметров:
1. целое число `status`: либо `AREA_BODY_ADDED` или `AREA_BODY_REMOVED` в зависимости от того, вошла или вышла из области другая форма тела,
2. [RID](type-RID.md) `body_rid`: [RID](type-RID.md) тела, которое вошло или вышло из области,
3. целое число `instance_id`: `ObjectID`, прикрепленный к телу,
4. целое число `body_shape_idx`: индекс формы тела, которое вошло или вышло из области,
5. целое число `self_shape_idx`: индекс формы области, в которую тело вошло или вышло. 
Подсчитывая (или отслеживая) входящие и выходящие формы, можно определить, входит ли тело (со всеми его формами) в первый раз или выходит в последний раз.

<a id="entry-fd827e8f66a985"></a>

### `_area_set_monitorable(area: RID, monitorable: bool) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-4a083cb8f41c46"></a>

### `_area_set_param(area: RID, param: int, value: Variant) → void`

Модификаторы `virtual required`

Аргумент `param` · Перечисление `PhysicsServer3D.AreaParameter`

Обработчик операции `PhysicsServer3D.area_set_param`. Контракт базового метода приведён ниже.

Устанавливает значение параметра области. Список доступных параметров находится в константах `AreaParameter`.

<a id="entry-5e1af58ce89bdf"></a>

### `_area_set_ray_pickable(area: RID, enable: bool) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.area_set_ray_pickable`. Контракт базового метода приведён ниже.

Позволяет выбирать объекты с помощью лучей.

<a id="entry-784cf4271e78ba"></a>

### `_area_set_shape(area: RID, shape_idx: int, shape: RID) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.area_set_shape`. Контракт базового метода приведён ниже.

Заменяет заданную форму области другой. Старая форма выбирается по ее индексу, новая — по ее [RID](type-RID.md).

<a id="entry-1527ac4380562c"></a>

### `_area_set_shape_disabled(area: RID, shape_idx: int, disabled: bool) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-a234a186866ee9"></a>

### `_area_set_shape_transform(area: RID, shape_idx: int, transform: Transform3D) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.area_set_shape_transform`. Контракт базового метода приведён ниже.

Задает матрицу преобразования для формы области.

<a id="entry-cd385b5325b5cb"></a>

### `_area_set_space(area: RID, space: RID) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.area_set_space`. Контракт базового метода приведён ниже.

Назначает пространство области.

<a id="entry-38845e26e0ad19"></a>

### `_area_set_transform(area: RID, transform: Transform3D) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.area_set_transform`. Контракт базового метода приведён ниже.

Задает матрицу преобразования для области.

<a id="entry-0ab24ba7da6ccf"></a>

### `_body_add_collision_exception(body: RID, excepted_body: RID) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_add_collision_exception`. Контракт базового метода приведён ниже.

Добавляет тело в список тел, освобожденных от столкновений.

<a id="entry-0f36ae45f0e611"></a>

### `_body_add_constant_central_force(body: RID, force: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_add_constant_central_force`. Контракт базового метода приведён ниже.

Добавляет постоянную направленную силу, не влияя на вращение, которая продолжает применяться с течением времени, пока не будет очищена с помощью `body_set_constant_force(body, Vector3(0, 0, 0))`.
Это эквивалентно использованию `body_add_constant_force` в центре масс тела.

<a id="entry-047f9f4941a77f"></a>

### `_body_add_constant_force(body: RID, force: Vector3, position: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_add_constant_force`. Контракт базового метода приведён ниже.

Добавляет к телу постоянную позиционную силу, которая продолжает применяться с течением времени, пока не будет очищена с помощью `body_set_constant_force(body, Vector3(0, 0, 0))`.
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-df10e46af8c78b"></a>

### `_body_add_constant_torque(body: RID, torque: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_add_constant_torque`. Контракт базового метода приведён ниже.

Добавляет постоянную вращательную силу, не влияя на положение, которая продолжает применяться с течением времени, пока не будет очищена с помощью `body_set_constant_torque(body, Vector3(0, 0, 0))`.

<a id="entry-2316a5a69c8f3f"></a>

### `_body_add_shape(body: RID, shape: RID, transform: Transform3D, disabled: bool) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_add_shape`. Контракт базового метода приведён ниже.

Добавляет форму к телу вместе с матрицей преобразования. Формы обычно ссылаются по их индексу, поэтому следует отслеживать, какая форма имеет заданный индекс.

<a id="entry-d2b2a485e55c37"></a>

### `_body_apply_central_force(body: RID, force: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_apply_central_force`. Контракт базового метода приведён ниже.

Применяет направленную силу, не влияя на вращение. Сила зависит от времени и должна применяться при каждом обновлении физики.
Это эквивалентно использованию `body_apply_force` в центре масс тела.

<a id="entry-ca3ade91d4b420"></a>

### `_body_apply_central_impulse(body: RID, impulse: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_apply_central_impulse`. Контракт базового метода приведён ниже.

Применяет направленный импульс, не влияя на вращение.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
Это эквивалентно использованию `body_apply_impulse` в центре масс тела.

<a id="entry-1b9e19ab64d35c"></a>

### `_body_apply_force(body: RID, force: Vector3, position: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_apply_force`. Контракт базового метода приведён ниже.

Применяет позиционированную силу к телу. Сила зависит от времени и должна применяться при каждом обновлении физики.
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-85a76e6553aa2d"></a>

### `_body_apply_impulse(body: RID, impulse: Vector3, position: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_apply_impulse`. Контракт базового метода приведён ниже.

Применяет позиционированный импульс к телу.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-2fca4fa3843a73"></a>

### `_body_apply_torque(body: RID, torque: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_apply_torque`. Контракт базового метода приведён ниже.

Применяет вращательную силу, не влияя на положение. Сила зависит от времени и должна применяться при каждом обновлении физики.

<a id="entry-776501c158ae34"></a>

### `_body_apply_torque_impulse(body: RID, impulse: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_apply_torque_impulse`. Контракт базового метода приведён ниже.

Применяет вращательный импульс к телу, не влияя на положение.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").

<a id="entry-39693edd2aaeaa"></a>

### `_body_attach_object_instance_id(body: RID, id: int) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_attach_object_instance_id`. Контракт базового метода приведён ниже.

Назначает область потомку [Object](type-Object.md), чтобы она могла существовать в дереве узлов.

<a id="entry-348903cf81ab1f"></a>

### `_body_clear_shapes(body: RID) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_clear_shapes`. Контракт базового метода приведён ниже.

Удаляет все формы из тела.

<a id="entry-d9c1ee6c847073"></a>

### `_body_create() → RID`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_create`. Контракт базового метода приведён ниже.

Создает объект 3D-тела на физическом сервере и возвращает [RID](type-RID.md), который его идентифицирует. Настройки по умолчанию для созданной области включают слой столкновения и маску, установленные на `1`, и режим тела, установленный на `BODY_MODE_RIGID`.
Используйте `body_add_shape`, чтобы добавить к нему формы, используйте `body_set_state`, чтобы задать его преобразование, и используйте `body_set_space`, чтобы добавить тело в пространство.

<a id="entry-d8b304c85f09cb"></a>

### `_body_get_collision_exceptions(body: RID) → RID[]`

Модификаторы `virtual required const`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-bdc96ec3f4d5c2"></a>

### `_body_get_collision_layer(body: RID) → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.body_get_collision_layer`. Контракт базового метода приведён ниже.

Возвращает физический слой или слои, к которым принадлежит тело.

<a id="entry-646c32ffdc6fae"></a>

### `_body_get_collision_mask(body: RID) → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.body_get_collision_mask`. Контракт базового метода приведён ниже.

Возвращает физический слой или слои, с которыми может сталкиваться тело.

<a id="entry-56f0ac99f2717e"></a>

### `_body_get_collision_priority(body: RID) → float`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.body_get_collision_priority`. Контракт базового метода приведён ниже.

Возвращает приоритет столкновения тела.

<a id="entry-8049ea0b8ea15c"></a>

### `_body_get_constant_force(body: RID) → Vector3`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.body_get_constant_force`. Контракт базового метода приведён ниже.

Возвращает общие постоянные позиционные силы тела, применяемые во время каждого обновления физики.
См. `body_add_constant_force` и `body_add_constant_central_force`.

<a id="entry-66c32aa113f944"></a>

### `_body_get_constant_torque(body: RID) → Vector3`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.body_get_constant_torque`. Контракт базового метода приведён ниже.

Возвращает общие постоянные вращательные силы тела, применяемые во время каждого обновления физики.
См. `body_add_constant_torque`.

<a id="entry-c7617f38c908d3"></a>

### `_body_get_contacts_reported_depth_threshold(body: RID) → float`

Модификаторы `virtual required const`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-ccedba7a357bef"></a>

### `_body_get_direct_state(body: RID) → PhysicsDirectBodyState3D`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_get_direct_state`. Контракт базового метода приведён ниже.

Возвращает [PhysicsDirectBodyState3D](type-PhysicsDirectBodyState3D.md) тела. Возвращает `null`, если тело уничтожено или удалено из физического пространства.

<a id="entry-6aef3ecd08d8cc"></a>

### `_body_get_max_contacts_reported(body: RID) → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.body_get_max_contacts_reported`. Контракт базового метода приведён ниже.

Возвращает максимальное количество контактов, которые могут быть сообщены. См. `body_set_max_contacts_reported`.

<a id="entry-db04d060729e6f"></a>

### `_body_get_mode(body: RID) → int`

Модификаторы `virtual required const`

Перечисление результата `PhysicsServer3D.BodyMode`

Обработчик операции `PhysicsServer3D.body_get_mode`. Контракт базового метода приведён ниже.

Возвращает режим тела.

<a id="entry-f54abc421dafd4"></a>

### `_body_get_object_instance_id(body: RID) → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.body_get_object_instance_id`. Контракт базового метода приведён ниже.

Получает идентификатор экземпляра объекта, которому назначена область.

<a id="entry-4d687036cd6bc1"></a>

### `_body_get_param(body: RID, param: int) → Variant`

Модификаторы `virtual required const`

Аргумент `param` · Перечисление `PhysicsServer3D.BodyParameter`

Обработчик операции `PhysicsServer3D.body_get_param`. Контракт базового метода приведён ниже.

Возвращает значение параметра тела. Список доступных параметров находится в константах `BodyParameter`.

<a id="entry-c28ebcf267be14"></a>

### `_body_get_shape(body: RID, shape_idx: int) → RID`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.body_get_shape`. Контракт базового метода приведён ниже.

Возвращает [RID](type-RID.md) n-й формы тела.

<a id="entry-54fb0a6a6a05c3"></a>

### `_body_get_shape_count(body: RID) → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.body_get_shape_count`. Контракт базового метода приведён ниже.

Возвращает количество фигур, назначенных телу.

<a id="entry-0682849d3220ae"></a>

### `_body_get_shape_transform(body: RID, shape_idx: int) → Transform3D`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.body_get_shape_transform`. Контракт базового метода приведён ниже.

Возвращает матрицу преобразования формы тела.

<a id="entry-db310edbe3d29b"></a>

### `_body_get_space(body: RID) → RID`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.body_get_space`. Контракт базового метода приведён ниже.

Возвращает [RID](type-RID.md) пространства, назначенного телу.

<a id="entry-b561f1d74810ad"></a>

### `_body_get_state(body: RID, state: int) → Variant`

Модификаторы `virtual required const`

Аргумент `state` · Перечисление `PhysicsServer3D.BodyState`

Обработчик операции `PhysicsServer3D.body_get_state`. Контракт базового метода приведён ниже.

Возвращает состояние тела.

<a id="entry-6aca6c83af36dc"></a>

### `_body_get_user_flags(body: RID) → int`

Модификаторы `virtual required const`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-954ef7da9e1b24"></a>

### `_body_is_axis_locked(body: RID, axis: int) → bool`

Модификаторы `virtual required const`

Аргумент `axis` · Перечисление `PhysicsServer3D.BodyAxis`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-00d756c4aa8032"></a>

### `_body_is_continuous_collision_detection_enabled(body: RID) → bool`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.body_is_continuous_collision_detection_enabled`. Контракт базового метода приведён ниже.

Если `true`, включен режим непрерывного обнаружения столкновений.

<a id="entry-678c6d34b7e2cd"></a>

### `_body_is_omitting_force_integration(body: RID) → bool`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.body_is_omitting_force_integration`. Контракт базового метода приведён ниже.

Возвращает `true`, если тело пропускает стандартную интеграцию силы. См. `body_set_omit_force_integration`.

<a id="entry-0d3c2950b54308"></a>

### `_body_remove_collision_exception(body: RID, excepted_body: RID) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_remove_collision_exception`. Контракт базового метода приведён ниже.

Удаляет тело из списка тел, освобожденных от столкновений.
Непрерывное обнаружение столкновений пытается предсказать, где движущееся тело столкнется, вместо того, чтобы перемещать его и корректировать его движение в случае столкновения.

<a id="entry-cb7f85892cf4df"></a>

### `_body_remove_shape(body: RID, shape_idx: int) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_remove_shape`. Контракт базового метода приведён ниже.

Удаляет форму из тела. Сама форма не удаляется, поэтому ее можно использовать повторно.

<a id="entry-8e846fb3efa36e"></a>

### `_body_reset_mass_properties(body: RID) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_reset_mass_properties`. Контракт базового метода приведён ниже.

Восстанавливает инерцию и центр масс по умолчанию на основе форм, чтобы отменить любые пользовательские значения, ранее установленные с помощью `body_set_param`.

<a id="entry-004808f5151d64"></a>

### `_body_set_axis_lock(body: RID, axis: int, lock: bool) → void`

Модификаторы `virtual required`

Аргумент `axis` · Перечисление `PhysicsServer3D.BodyAxis`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-d3975590700692"></a>

### `_body_set_axis_velocity(body: RID, axis_velocity: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_set_axis_velocity`. Контракт базового метода приведён ниже.

Устанавливает скорость оси. Скорость в данной векторной оси будет установлена как заданная длина вектора. Это полезно для поведения прыжка.

<a id="entry-7a482952a843ac"></a>

### `_body_set_collision_layer(body: RID, layer: int) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_set_collision_layer`. Контракт базового метода приведён ниже.

Устанавливает физический слой или слои, к которым принадлежит тело.

<a id="entry-574f41fe7e2db3"></a>

### `_body_set_collision_mask(body: RID, mask: int) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_set_collision_mask`. Контракт базового метода приведён ниже.

Устанавливает физический слой или слои, с которыми может сталкиваться тело.

<a id="entry-4c5563ef184c03"></a>

### `_body_set_collision_priority(body: RID, priority: float) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_set_collision_priority`. Контракт базового метода приведён ниже.

Устанавливает приоритет столкновения тела.

<a id="entry-07c22f2cf3ea7c"></a>

### `_body_set_constant_force(body: RID, force: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_set_constant_force`. Контракт базового метода приведён ниже.

Устанавливает общие постоянные позиционные силы тела, применяемые во время каждого обновления физики.
См. `body_add_constant_force` и `body_add_constant_central_force`.

<a id="entry-6b38e46e0994f6"></a>

### `_body_set_constant_torque(body: RID, torque: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_set_constant_torque`. Контракт базового метода приведён ниже.

Устанавливает общие постоянные вращательные силы тела, применяемые во время каждого обновления физики.
См. `body_add_constant_torque`.

<a id="entry-af0a01b8a81968"></a>

### `_body_set_contacts_reported_depth_threshold(body: RID, threshold: float) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-de86d71f413215"></a>

### `_body_set_enable_continuous_collision_detection(body: RID, enable: bool) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_set_enable_continuous_collision_detection`. Контракт базового метода приведён ниже.

Если `true`, режим непрерывного обнаружения столкновений включен.
Непрерывное обнаружение столкновений пытается предсказать, где движущееся тело столкнется, вместо того, чтобы перемещать его и корректировать его движение в случае столкновения.

<a id="entry-a41d904eca9302"></a>

### `_body_set_force_integration_callback(body: RID, callable: Callable, userdata: Variant) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_set_force_integration_callback`. Контракт базового метода приведён ниже.

Устанавливает функцию обратного вызова интегрирования силы тела на `callable`. Используйте пустой [Callable](type-Callable.md) (`Callable()`), чтобы очистить пользовательский обратный вызов.
Функция `callable` будет вызываться каждый физический тик перед стандартным интегрированием силы (см. `body_set_omit_force_integration`). Ее можно использовать, например, для обновления линейной и угловой скорости тела на основе контакта с другими телами.
Если `userdata` не является `null`, функция `callable` должна принимать следующие два параметра:
1. `state`: [PhysicsDirectBodyState3D](type-PhysicsDirectBodyState3D.md), используемый для получения и изменения состояния тела,
2. `userdata`: [Variant](type-Variant.md); ее значением будет `userdata`, переданный в этот метод.
Если `userdata` равен `null`, то `callable` должен принимать только параметр `state`.

<a id="entry-6b8cc902a25149"></a>

### `_body_set_max_contacts_reported(body: RID, amount: int) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_set_max_contacts_reported`. Контракт базового метода приведён ниже.

Устанавливает максимальное количество контактов для отчета. Органы могут вести журнал контактов с другими органами. Это включается путем установки максимального количества сообщаемых контактов на число больше 0.

<a id="entry-931002618426c0"></a>

### `_body_set_mode(body: RID, mode: int) → void`

Модификаторы `virtual required`

Аргумент `mode` · Перечисление `PhysicsServer3D.BodyMode`

Обработчик операции `PhysicsServer3D.body_set_mode`. Контракт базового метода приведён ниже.

Устанавливает режим тела.

<a id="entry-de31c45a3c1da8"></a>

### `_body_set_omit_force_integration(body: RID, enable: bool) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_set_omit_force_integration`. Контракт базового метода приведён ниже.

Устанавливает, будет ли тело пропускать стандартную интеграцию силы. Если `enable` равно `true`, тело не будет автоматически использовать приложенные силы, крутящие моменты и демпфирование для обновления линейной и угловой скорости тела. В этом случае `body_set_force_integration_callback` можно использовать для ручного обновления линейной и угловой скорости.
Этот метод вызывается, когда задано свойство `RigidBody3D.custom_integrator`.

<a id="entry-a29feaf23b3583"></a>

### `_body_set_param(body: RID, param: int, value: Variant) → void`

Модификаторы `virtual required`

Аргумент `param` · Перечисление `PhysicsServer3D.BodyParameter`

Обработчик операции `PhysicsServer3D.body_set_param`. Контракт базового метода приведён ниже.

Устанавливает параметр тела. Список доступных параметров находится в константах `BodyParameter`.

<a id="entry-a13aa4d61280be"></a>

### `_body_set_ray_pickable(body: RID, enable: bool) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_set_ray_pickable`. Контракт базового метода приведён ниже.

Устанавливает возможность выбора тела лучами, если установлен `enable`.

<a id="entry-0382e7f363b01b"></a>

### `_body_set_shape(body: RID, shape_idx: int, shape: RID) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_set_shape`. Контракт базового метода приведён ниже.

Заменяет заданную форму тела другой. Старая форма выбирается по ее индексу, новая — по ее [RID](type-RID.md).

<a id="entry-4e5a47ac0f0807"></a>

### `_body_set_shape_disabled(body: RID, shape_idx: int, disabled: bool) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-d5aa5a7e9d5f59"></a>

### `_body_set_shape_transform(body: RID, shape_idx: int, transform: Transform3D) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_set_shape_transform`. Контракт базового метода приведён ниже.

Задает матрицу преобразования для формы тела.

<a id="entry-69d72111b394fe"></a>

### `_body_set_space(body: RID, space: RID) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_set_space`. Контракт базового метода приведён ниже.

Назначает пространство телу (см. `space_create`).

<a id="entry-85e87430d34b07"></a>

### `_body_set_state(body: RID, state: int, value: Variant) → void`

Модификаторы `virtual required`

Аргумент `state` · Перечисление `PhysicsServer3D.BodyState`

Обработчик операции `PhysicsServer3D.body_set_state`. Контракт базового метода приведён ниже.

Устанавливает состояние тела.

<a id="entry-b0fc07b4471a36"></a>

### `_body_set_state_sync_callback(body: RID, callable: Callable) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.body_set_state_sync_callback`. Контракт базового метода приведён ниже.

Устанавливает функцию обратного вызова синхронизации состояния тела на `callable`. Используйте пустой [Callable](type-Callable.md) (`Callable()`), чтобы очистить обратный вызов.
Функция `callable` будет вызываться каждый физический кадр, предполагая, что тело было активно во время предыдущего физического тика, и может использоваться для получения последнего состояния с физического сервера.
Функция `callable` должна принимать следующие параметры:
1. `state`: [PhysicsDirectBodyState3D](type-PhysicsDirectBodyState3D.md), используемый для получения состояния тела.

<a id="entry-b797169c5add77"></a>

### `_body_set_user_flags(body: RID, flags: int) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-022f9cac488743"></a>

### `_body_test_motion(body: RID, from: Transform3D, motion: Vector3, margin: float, max_collisions: int, collide_separation_ray: bool, recovery_as_collision: bool, r_result: PhysicsServer3DExtensionMotionResult*) → bool`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.body_test_motion`. Контракт базового метода приведён ниже.

Возвращает `true`, если столкновение возникнет в результате движения по вектору движения из заданной точки в пространстве. [PhysicsTestMotionParameters3D](type-PhysicsTestMotionParameters3D.md) передается для установки параметров движения. [PhysicsTestMotionResult3D](type-PhysicsTestMotionResult3D.md) может быть передан для возврата дополнительной информации.

<a id="entry-89f67a4f07847f"></a>

### `_box_shape_create() → RID`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.box_shape_create`. Контракт базового метода приведён ниже.

Создает 3D форму параллелепипеда на физическом сервере и возвращает [RID](type-RID.md), который ее идентифицирует. Используйте `shape_set_data` для установки половинных границ параллелепипеда.

<a id="entry-cb4157d5e5656b"></a>

### `_capsule_shape_create() → RID`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.capsule_shape_create`. Контракт базового метода приведён ниже.

Создает 3D капсулообразную форму на физическом сервере и возвращает [RID](type-RID.md), идентифицирующий ее. Используйте `shape_set_data` для установки высоты и радиуса капсулы.

<a id="entry-178d290d9c524e"></a>

### `_concave_polygon_shape_create() → RID`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.concave_polygon_shape_create`. Контракт базового метода приведён ниже.

Создает 3D вогнутую многоугольную фигуру на физическом сервере и возвращает [RID](type-RID.md), идентифицирующий ее. Используйте `shape_set_data` для задания треугольников вогнутого многоугольника.

<a id="entry-97c2e675815815"></a>

### `_cone_twist_joint_get_param(joint: RID, param: int) → float`

Модификаторы `virtual required const`

Аргумент `param` · Перечисление `PhysicsServer3D.ConeTwistJointParam`

Обработчик операции `PhysicsServer3D.cone_twist_joint_get_param`. Контракт базового метода приведён ниже.

Получает параметр конусного скручивающего соединения (twist joint).

<a id="entry-bc070badb3a6b9"></a>

### `_cone_twist_joint_set_param(joint: RID, param: int, value: float) → void`

Модификаторы `virtual required`

Аргумент `param` · Перечисление `PhysicsServer3D.ConeTwistJointParam`

Обработчик операции `PhysicsServer3D.cone_twist_joint_set_param`. Контракт базового метода приведён ниже.

Устанавливает параметр конусного скручивания (twist joint).

<a id="entry-707fdb8e8067fe"></a>

### `_convex_polygon_shape_create() → RID`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.convex_polygon_shape_create`. Контракт базового метода приведён ниже.

Создает 3D выпуклую многоугольную фигуру на физическом сервере и возвращает [RID](type-RID.md), идентифицирующий ее. Используйте `shape_set_data` для установки точек выпуклого многоугольника.

<a id="entry-e585e06f3da0f3"></a>

### `_custom_shape_create() → RID`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.custom_shape_create`. Контракт базового метода приведён ниже.

Создает пользовательскую фигуру в физическом сервере и возвращает [RID](type-RID.md), который ее идентифицирует. Используйте `shape_set_data` для установки данных фигуры.
**Примечание:** Встроенные физические серверы не поддерживают пользовательские фигуры, поэтому вызов этого метода всегда приводит к ошибке при использовании Godot Physics или Jolt Physics. Пользовательские физические серверы, реализованные как GDExtensions, могут поддерживать пользовательские фигуры.

<a id="entry-8e6a41ec22e3ef"></a>

### `_cylinder_shape_create() → RID`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.cylinder_shape_create`. Контракт базового метода приведён ниже.

Создает 3D цилиндрическую форму на физическом сервере и возвращает [RID](type-RID.md), который ее идентифицирует. Используйте `shape_set_data` для установки высоты и радиуса цилиндра.

<a id="entry-f8da6da1ec18fc"></a>

### `_end_sync() → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-4205500be53016"></a>

### `_finish() → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-bbb15cbd706bad"></a>

### `_flush_queries() → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-af8c88dbcd67e4"></a>

### `_free_rid(rid: RID) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.free_rid`. Контракт базового метода приведён ниже.

Уничтожает любой из объектов, созданных PhysicsServer3D. Если переданный [RID](type-RID.md) не является одним из объектов, которые могут быть созданы PhysicsServer3D, на консоль будет отправлена ошибка.

<a id="entry-093fc6f53dbbd3"></a>

### `_generic_6dof_joint_get_flag(joint: RID, axis: int, flag: int) → bool`

Модификаторы `virtual required const`

Аргумент `axis` · Перечисление `Vector3.Axis`

Аргумент `flag` · Перечисление `PhysicsServer3D.G6DOFJointAxisFlag`

Обработчик операции `PhysicsServer3D.generic_6dof_joint_get_flag`. Контракт базового метода приведён ниже.

Возвращает значение универсального флага соединения 6DOF.

<a id="entry-30e8b386220284"></a>

### `_generic_6dof_joint_get_param(joint: RID, axis: int, param: int) → float`

Модификаторы `virtual required const`

Аргумент `axis` · Перечисление `Vector3.Axis`

Аргумент `param` · Перечисление `PhysicsServer3D.G6DOFJointAxisParam`

Обработчик операции `PhysicsServer3D.generic_6dof_joint_get_param`. Контракт базового метода приведён ниже.

Возвращает значение универсального параметра соединения 6DOF.

<a id="entry-80fd2ec97cb9c4"></a>

### `_generic_6dof_joint_set_flag(joint: RID, axis: int, flag: int, enable: bool) → void`

Модификаторы `virtual required`

Аргумент `axis` · Перечисление `Vector3.Axis`

Аргумент `flag` · Перечисление `PhysicsServer3D.G6DOFJointAxisFlag`

Обработчик операции `PhysicsServer3D.generic_6dof_joint_set_flag`. Контракт базового метода приведён ниже.

Устанавливает значение заданного универсального флага соединения 6DOF.

<a id="entry-9c6f89bfa7fd72"></a>

### `_generic_6dof_joint_set_param(joint: RID, axis: int, param: int, value: float) → void`

Модификаторы `virtual required`

Аргумент `axis` · Перечисление `Vector3.Axis`

Аргумент `param` · Перечисление `PhysicsServer3D.G6DOFJointAxisParam`

Обработчик операции `PhysicsServer3D.generic_6dof_joint_set_param`. Контракт базового метода приведён ниже.

Устанавливает значение заданного универсального параметра соединения 6DOF.

<a id="entry-8281572f052979"></a>

### `_get_process_info(process_info: int) → int`

Модификаторы `virtual required`

Аргумент `process_info` · Перечисление `PhysicsServer3D.ProcessInfo`

Обработчик операции `PhysicsServer3D.get_process_info`. Контракт базового метода приведён ниже.

Возвращает значение состояния физического движка, заданное `process_info`.

<a id="entry-59bee98acdddc3"></a>

### `_heightmap_shape_create() → RID`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.heightmap_shape_create`. Контракт базового метода приведён ниже.

Создает 3D карту высот на физическом сервере и возвращает [RID](type-RID.md), который ее идентифицирует. Используйте `shape_set_data` для установки данных карты высот.

<a id="entry-74237c4584e536"></a>

### `_hinge_joint_get_flag(joint: RID, flag: int) → bool`

Модификаторы `virtual required const`

Аргумент `flag` · Перечисление `PhysicsServer3D.HingeJointFlag`

Обработчик операции `PhysicsServer3D.hinge_joint_get_flag`. Контракт базового метода приведён ниже.

Получает флаг шарнирного соединения.

<a id="entry-ec95d066e0a38e"></a>

### `_hinge_joint_get_param(joint: RID, param: int) → float`

Модификаторы `virtual required const`

Аргумент `param` · Перечисление `PhysicsServer3D.HingeJointParam`

Обработчик операции `PhysicsServer3D.hinge_joint_get_param`. Контракт базового метода приведён ниже.

Получает параметр шарнирного соединения.

<a id="entry-cb59eeca3212d5"></a>

### `_hinge_joint_set_flag(joint: RID, flag: int, enabled: bool) → void`

Модификаторы `virtual required`

Аргумент `flag` · Перечисление `PhysicsServer3D.HingeJointFlag`

Обработчик операции `PhysicsServer3D.hinge_joint_set_flag`. Контракт базового метода приведён ниже.

Устанавливает флаг шарнирного соединения.

<a id="entry-cb48a7a0803e0b"></a>

### `_hinge_joint_set_param(joint: RID, param: int, value: float) → void`

Модификаторы `virtual required`

Аргумент `param` · Перечисление `PhysicsServer3D.HingeJointParam`

Обработчик операции `PhysicsServer3D.hinge_joint_set_param`. Контракт базового метода приведён ниже.

Устанавливает параметр шарнирного соединения.

<a id="entry-6d2b635d49398d"></a>

### `_init() → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-795898c42498d8"></a>

### `_is_flushing_queries() → bool`

Модификаторы `virtual required const`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-12c07fd91ba95c"></a>

### `_joint_clear(joint: RID) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-9f38b4c58b8492"></a>

### `_joint_create() → RID`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-e78e3c9bb0fc31"></a>

### `_joint_disable_collisions_between_bodies(joint: RID, disable: bool) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.joint_disable_collisions_between_bodies`. Контракт базового метода приведён ниже.

Устанавливает, будут ли тела, прикрепленные к [Joint3D](type-Joint3D.md), сталкиваться друг с другом.

<a id="entry-d27be62d33e66f"></a>

### `_joint_get_solver_priority(joint: RID) → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.joint_get_solver_priority`. Контракт базового метода приведён ниже.

Получает значение приоритета Joint3D.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот метод всегда возвращает `1` при использовании Jolt Physics, поскольку он не поддерживает приоритет решателя соединений.

<a id="entry-b29664ababaf5b"></a>

### `_joint_get_type(joint: RID) → int`

Модификаторы `virtual required const`

Перечисление результата `PhysicsServer3D.JointType`

Обработчик операции `PhysicsServer3D.joint_get_type`. Контракт базового метода приведён ниже.

Возвращает тип Joint3D.

<a id="entry-451eccc9f7bfe6"></a>

### `_joint_is_disabled_collisions_between_bodies(joint: RID) → bool`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.joint_is_disabled_collisions_between_bodies`. Контракт базового метода приведён ниже.

Возвращает, будут ли тела, прикрепленные к [Joint3D](type-Joint3D.md), сталкиваться друг с другом.

<a id="entry-0888d247ec4963"></a>

### `_joint_make_cone_twist(joint: RID, body_A: RID, local_ref_A: Transform3D, body_B: RID, local_ref_B: Transform3D) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-0c2ae4a0ee730d"></a>

### `_joint_make_generic_6dof(joint: RID, body_A: RID, local_ref_A: Transform3D, body_B: RID, local_ref_B: Transform3D) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.joint_make_generic_6dof`. Контракт базового метода приведён ниже.

Сделайте шарнир универсальным с шестью степенями свободы (6DOF). Используйте `generic_6dof_joint_set_flag` и `generic_6dof_joint_set_param` для установки флагов и параметров шарнира соответственно.

<a id="entry-831c5508d16c26"></a>

### `_joint_make_hinge(joint: RID, body_A: RID, hinge_A: Transform3D, body_B: RID, hinge_B: Transform3D) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-41a32bd3fd6d53"></a>

### `_joint_make_hinge_simple(joint: RID, body_A: RID, pivot_A: Vector3, axis_A: Vector3, body_B: RID, pivot_B: Vector3, axis_B: Vector3) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-46873fa379d4a9"></a>

### `_joint_make_pin(joint: RID, body_A: RID, local_A: Vector3, body_B: RID, local_B: Vector3) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-64713cd854a4bc"></a>

### `_joint_make_slider(joint: RID, body_A: RID, local_ref_A: Transform3D, body_B: RID, local_ref_B: Transform3D) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-2294f7b28b1795"></a>

### `_joint_set_solver_priority(joint: RID, priority: int) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.joint_set_solver_priority`. Контракт базового метода приведён ниже.

Устанавливает значение приоритета Joint3D.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот метод не работает при использовании Jolt Physics, поскольку он не поддерживает приоритет решателя соединений.

<a id="entry-92a46e0d58cc07"></a>

### `_pin_joint_get_local_a(joint: RID) → Vector3`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.pin_joint_get_local_a`. Контракт базового метода приведён ниже.

Возвращает положение сустава в локальном пространстве тела a сустава.

<a id="entry-5e68a8c13d4e9c"></a>

### `_pin_joint_get_local_b(joint: RID) → Vector3`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.pin_joint_get_local_b`. Контракт базового метода приведён ниже.

Возвращает положение сочленения в локальном пространстве тела b сочленения.

<a id="entry-3d8476ec2122bf"></a>

### `_pin_joint_get_param(joint: RID, param: int) → float`

Модификаторы `virtual required const`

Аргумент `param` · Перечисление `PhysicsServer3D.PinJointParam`

Обработчик операции `PhysicsServer3D.pin_joint_get_param`. Контракт базового метода приведён ниже.

Получает параметр штифтового соединения (pin joint).

<a id="entry-06170aa84623f5"></a>

### `_pin_joint_set_local_a(joint: RID, local_A: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.pin_joint_set_local_a`. Контракт базового метода приведён ниже.

Устанавливает положение сустава в локальном пространстве тела a сустава.

<a id="entry-326a9cce8c41d0"></a>

### `_pin_joint_set_local_b(joint: RID, local_B: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.pin_joint_set_local_b`. Контракт базового метода приведён ниже.

Устанавливает положение сустава в локальном пространстве тела b сустава.

<a id="entry-62251a8b9d1b4b"></a>

### `_pin_joint_set_param(joint: RID, param: int, value: float) → void`

Модификаторы `virtual required`

Аргумент `param` · Перечисление `PhysicsServer3D.PinJointParam`

Обработчик операции `PhysicsServer3D.pin_joint_set_param`. Контракт базового метода приведён ниже.

Устанавливает параметр штифтового соединения.

<a id="entry-4b3a34a8824a12"></a>

### `_separation_ray_shape_create() → RID`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.separation_ray_shape_create`. Контракт базового метода приведён ниже.

Создает 3D форму разделительного луча на физическом сервере и возвращает [RID](type-RID.md), который ее идентифицирует. Используйте `shape_set_data` для установки свойств `length` и `slide_on_slope` формы.

<a id="entry-696f4d705e915d"></a>

### `_set_active(active: bool) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.set_active`. Контракт базового метода приведён ниже.

Активирует или деактивирует 3D физический движок.

<a id="entry-48e2a33e28d0a9"></a>

### `_shape_get_custom_solver_bias(shape: RID) → float`

Модификаторы `virtual required const`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-90f95d45a196b9"></a>

### `_shape_get_data(shape: RID) → Variant`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.shape_get_data`. Контракт базового метода приведён ниже.

Возвращает данные о форме, которые определяют её конфигурацию, например, полуграницы прямоугольника или треугольники вогнутой (тримешной) фигуры. Точный формат этих данных в каждом случае см. в `shape_set_data`.

<a id="entry-bd65299adc7132"></a>

### `_shape_get_margin(shape: RID) → float`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.shape_get_margin`. Контракт базового метода приведён ниже.

Возвращает границу столкновения для формы.
**Примечание:** Это не используется в Godot Physics, поэтому всегда будет возвращать `0`.

<a id="entry-b6277086974ee5"></a>

### `_shape_get_type(shape: RID) → int`

Модификаторы `virtual required const`

Перечисление результата `PhysicsServer3D.ShapeType`

Обработчик операции `PhysicsServer3D.shape_get_type`. Контракт базового метода приведён ниже.

Возвращает тип фигуры.

<a id="entry-bf373082cb1fa6"></a>

### `_shape_set_custom_solver_bias(shape: RID, bias: float) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-ab02e30287788b"></a>

### `_shape_set_data(shape: RID, data: Variant) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.shape_set_data`. Контракт базового метода приведён ниже.

Устанавливает данные фигуры, которые позволяют настроить фигуру. Передаваемые данные `data` зависят от типа фигуры (подробнее: `shape_get_type`):
- `SHAPE_WORLD_BOUNDARY`: [Plane](type-Plane.md),
- `SHAPE_SEPARATION_RAY`: словарь, содержащий ключ `«length»` со значением [float](type-float.md) и ключ `«slide_on_slope»` со значением [bool](type-bool.md),
- `SHAPE_SPHERE`: [float](type-float.md), являющийся радиусом сферы,
- `SHAPE_BOX`: [Vector3](type-Vector3.md), содержащий половину объёма прямоугольника,,
- `SHAPE_CAPSULE`: словарь, содержащий ключи `«height»` и `«radius»` со значениями [float](type-float.md),
- `SHAPE_CYLINDER`: словарь, содержащий ключи `«height»` и `«radius»` со значениями [float](type-float.md),
- `SHAPE_CONVEX_POLYGON`: массив точек [PackedVector3Array](type-PackedVector3Array.md), определяющих выпуклый многоугольник (форма будет выпуклой оболочкой точек),
- `SHAPE_CONCAVE_POLYGON`: словарь, содержащий ключ `«faces»` со значением [PackedVector3Array](type-PackedVector3Array.md) (с длиной, делящейся на 3, так что каждый набор из 3 точек образует грань) и ключ `«backface_collision"` со значением [bool](type-bool.md),
- `SHAPE_HEIGHTMAP`: словарь, содержащий ключи `«width»` и `«depth»` со значениями [int](type-int.md), и ключ `«heights»` со значением, которое является упакованным массивом чисел с плавающей запятой длиной `width * depth` (то есть [PackedFloat32Array](type-PackedFloat32Array.md) или [PackedFloat64Array](type-PackedFloat64Array.md), если Godot был скомпилирован с параметром `precision=double`), и, при необходимости, ключами `«min_height»` и `«max_height»` со значениями типа [float](type-float.md),
- `SHAPE_SOFT_BODY`: входные данные `data` игнорируются, и этот метод не имеет эффекта,
- `SHAPE_CUSTOM`: входные данные `data` интерпретируются пользовательским сервером физики, если он поддерживает пользовательские формы.

<a id="entry-15a67455f18159"></a>

### `_shape_set_margin(shape: RID, margin: float) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.shape_set_margin`. Контракт базового метода приведён ниже.

Устанавливает границу столкновения для формы.
**Примечание:** Это не используется в Godot Physics.

<a id="entry-41377c4feb6448"></a>

### `_slider_joint_get_param(joint: RID, param: int) → float`

Модификаторы `virtual required const`

Аргумент `param` · Перечисление `PhysicsServer3D.SliderJointParam`

Обработчик операции `PhysicsServer3D.slider_joint_get_param`. Контракт базового метода приведён ниже.

Получает параметр скользящего соединения.

<a id="entry-269c38b455c66e"></a>

### `_slider_joint_set_param(joint: RID, param: int, value: float) → void`

Модификаторы `virtual required`

Аргумент `param` · Перечисление `PhysicsServer3D.SliderJointParam`

Обработчик операции `PhysicsServer3D.slider_joint_set_param`. Контракт базового метода приведён ниже.

Получает параметр скользящего соединения.

<a id="entry-11751372c33ea6"></a>

### `_soft_body_add_collision_exception(body: RID, body_b: RID) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_add_collision_exception`. Контракт базового метода приведён ниже.

Добавляет указанное тело в список тел, освобожденных от столкновений.

<a id="entry-65637920dbf006"></a>

### `_soft_body_apply_central_force(body: RID, force: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_apply_central_force`. Контракт базового метода приведён ниже.

Распределяет и применяет силу ко всем точкам. Сила зависит от времени и должна применяться при каждом обновлении физики.

<a id="entry-77f5171d106b82"></a>

### `_soft_body_apply_central_impulse(body: RID, impulse: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_apply_central_impulse`. Контракт базового метода приведён ниже.

Распределяет и применяет импульс ко всем точкам.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").

<a id="entry-affe7d12772500"></a>

### `_soft_body_apply_point_force(body: RID, point_index: int, force: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_apply_point_force`. Контракт базового метода приведён ниже.

Прикладывает силу к точке. Сила зависит от времени и должна применяться при каждом обновлении физики.

<a id="entry-982b741397ed18"></a>

### `_soft_body_apply_point_impulse(body: RID, point_index: int, impulse: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_apply_point_impulse`. Контракт базового метода приведён ниже.

Применяет импульс к точке.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").

<a id="entry-85fa37b582b509"></a>

### `_soft_body_create() → RID`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_create`. Контракт базового метода приведён ниже.

Создает новое мягкое тело и возвращает его внутренний [RID](type-RID.md).

<a id="entry-fdcdc9c9c31902"></a>

### `_soft_body_get_bounds(body: RID) → AABB`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.soft_body_get_bounds`. Контракт базового метода приведён ниже.

Возвращает границы заданного мягкого тела в глобальных координатах.

<a id="entry-a4319df913ffc4"></a>

### `_soft_body_get_collision_exceptions(body: RID) → RID[]`

Модификаторы `virtual required const`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-3893e30756ce73"></a>

### `_soft_body_get_collision_layer(body: RID) → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.soft_body_get_collision_layer`. Контракт базового метода приведён ниже.

Возвращает физический слой или слои, к которым принадлежит заданное мягкое тело.

<a id="entry-0ac76254d4d729"></a>

### `_soft_body_get_collision_mask(body: RID) → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.soft_body_get_collision_mask`. Контракт базового метода приведён ниже.

Возвращает физический слой или слои, с которыми может сталкиваться заданное мягкое тело.

<a id="entry-579725f7c78a96"></a>

### `_soft_body_get_damping_coefficient(body: RID) → float`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.soft_body_get_damping_coefficient`. Контракт базового метода приведён ниже.

Возвращает коэффициент затухания заданного мягкого тела.

<a id="entry-0c61102b0510e5"></a>

### `_soft_body_get_drag_coefficient(body: RID) → float`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.soft_body_get_drag_coefficient`. Контракт базового метода приведён ниже.

Возвращает коэффициент сопротивления заданного мягкого тела.

<a id="entry-402f87467468e9"></a>

### `_soft_body_get_linear_stiffness(body: RID) → float`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.soft_body_get_linear_stiffness`. Контракт базового метода приведён ниже.

Возвращает линейную жесткость заданного мягкого тела.

<a id="entry-20e407b0b8129e"></a>

### `_soft_body_get_point_global_position(body: RID, point_index: int) → Vector3`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.soft_body_get_point_global_position`. Контракт базового метода приведён ниже.

Возвращает текущее положение заданной точки мягкого тела в глобальных координатах.

<a id="entry-fd983cf3a63986"></a>

### `_soft_body_get_pressure_coefficient(body: RID) → float`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.soft_body_get_pressure_coefficient`. Контракт базового метода приведён ниже.

Возвращает коэффициент давления заданного мягкого тела.

<a id="entry-9677320762ff3f"></a>

### `_soft_body_get_shrinking_factor(body: RID) → float`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.soft_body_get_shrinking_factor`. Контракт базового метода приведён ниже.

Возвращает коэффициент сжатия заданного мягкого тела (soft body).

<a id="entry-86052579656d1d"></a>

### `_soft_body_get_simulation_precision(body: RID) → int`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.soft_body_get_simulation_precision`. Контракт базового метода приведён ниже.

Возвращает точность моделирования заданного мягкого тела.

<a id="entry-f905125cea17f1"></a>

### `_soft_body_get_space(body: RID) → RID`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.soft_body_get_space`. Контракт базового метода приведён ниже.

Возвращает [RID](type-RID.md) пространства, назначенного данному мягкому телу.

<a id="entry-7d22324ca9ff38"></a>

### `_soft_body_get_state(body: RID, state: int) → Variant`

Модификаторы `virtual required const`

Аргумент `state` · Перечисление `PhysicsServer3D.BodyState`

Обработчик операции `PhysicsServer3D.soft_body_get_state`. Контракт базового метода приведён ниже.

Возвращает заданное состояние мягкого тела.
**Примечание:** Реализация физики Godot по умолчанию не поддерживает `BODY_STATE_LINEAR_VELOCITY`, `BODY_STATE_ANGULAR_VELOCITY`, `BODY_STATE_SLEEPING` или `BODY_STATE_CAN_SLEEP`.

<a id="entry-37f68bcefe75f8"></a>

### `_soft_body_get_total_mass(body: RID) → float`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.soft_body_get_total_mass`. Контракт базового метода приведён ниже.

Возвращает общую массу, присвоенную данному мягкому телу.

<a id="entry-318999bdbd5530"></a>

### `_soft_body_is_point_pinned(body: RID, point_index: int) → bool`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.soft_body_is_point_pinned`. Контракт базового метода приведён ниже.

Возвращает, закреплённую ли заданную точку мягкого тела.

<a id="entry-4d69345299a64b"></a>

### `_soft_body_move_point(body: RID, point_index: int, global_position: Vector3) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_move_point`. Контракт базового метода приведён ниже.

Перемещает заданную точку мягкого тела в положение в глобальных координатах.

<a id="entry-a7b1c3e8e8cf7d"></a>

### `_soft_body_pin_point(body: RID, point_index: int, pin: bool) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_pin_point`. Контракт базового метода приведён ниже.

Прикрепляет или открепляет заданную точку мягкого тела на основе значения `pin`.
**Примечание:** Прикрепление точки фактически делает ее кинематической, предотвращая воздействие на нее сил, но вы все равно можете перемещать ее с помощью `soft_body_move_point`.

<a id="entry-7186e96c2c9d0d"></a>

### `_soft_body_remove_all_pinned_points(body: RID) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_remove_all_pinned_points`. Контракт базового метода приведён ниже.

Открепляет все точки заданного мягкого тела.

<a id="entry-66d4a182f8d4bc"></a>

### `_soft_body_remove_collision_exception(body: RID, body_b: RID) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_remove_collision_exception`. Контракт базового метода приведён ниже.

Удаляет указанное тело из списка тел, освобожденных от столкновений.

<a id="entry-27747578e82057"></a>

### `_soft_body_set_collision_layer(body: RID, layer: int) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_set_collision_layer`. Контракт базового метода приведён ниже.

Устанавливает физический слой или слои, к которым принадлежит заданное мягкое тело.

<a id="entry-3add92b5dcba75"></a>

### `_soft_body_set_collision_mask(body: RID, mask: int) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_set_collision_mask`. Контракт базового метода приведён ниже.

Устанавливает физический слой или слои, с которыми может сталкиваться заданное мягкое тело.

<a id="entry-e12d575e976377"></a>

### `_soft_body_set_damping_coefficient(body: RID, damping_coefficient: float) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_set_damping_coefficient`. Контракт базового метода приведён ниже.

Устанавливает коэффициент затухания данного мягкого тела. Более высокие значения будут замедлять тело более заметно при приложении сил.

<a id="entry-c90d77ef014ad4"></a>

### `_soft_body_set_drag_coefficient(body: RID, drag_coefficient: float) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_set_drag_coefficient`. Контракт базового метода приведён ниже.

Устанавливает коэффициент сопротивления данного мягкого тела. Более высокие значения увеличивают сопротивление воздуха этого тела.
**Примечание:** Это значение в настоящее время не используется в стандартной реализации физики Godot.

<a id="entry-708f26029e4a0e"></a>

### `_soft_body_set_linear_stiffness(body: RID, linear_stiffness: float) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_set_linear_stiffness`. Контракт базового метода приведён ниже.

Устанавливает линейную жесткость заданного мягкого тела. Более высокие значения приведут к более жесткому телу, а более низкие значения увеличат способность тела изгибаться. Значение может быть между `0.0` и `1.0` (включительно).

<a id="entry-a0971c9764af5b"></a>

### `_soft_body_set_mesh(body: RID, mesh: RID) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_set_mesh`. Контракт базового метода приведён ниже.

Устанавливает сетку заданного мягкого тела.

<a id="entry-4343a70996b78e"></a>

### `_soft_body_set_pressure_coefficient(body: RID, pressure_coefficient: float) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_set_pressure_coefficient`. Контракт базового метода приведён ниже.

Устанавливает коэффициент давления данного мягкого тела. Имитирует нарастание давления изнутри этого тела. Более высокие значения увеличивают силу этого эффекта.

<a id="entry-3e0bf624a0f792"></a>

### `_soft_body_set_ray_pickable(body: RID, enable: bool) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_set_ray_pickable`. Контракт базового метода приведён ниже.

Устанавливает, будет ли заданное мягкое тело доступно для выбора при использовании выбора объекта.

<a id="entry-7bc3b3ab27c85b"></a>

### `_soft_body_set_shrinking_factor(body: RID, shrinking_factor: float) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_set_shrinking_factor`. Контракт базового метода приведён ниже.

Устанавливает коэффициент сжатия заданного мягкого тела.

<a id="entry-c78d6012e4bc41"></a>

### `_soft_body_set_simulation_precision(body: RID, simulation_precision: int) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_set_simulation_precision`. Контракт базового метода приведён ниже.

Устанавливает точность моделирования данного мягкого тела. Увеличение этого значения улучшит результирующее моделирование, но может повлиять на производительность. Используйте с осторожностью.

<a id="entry-91aa4ffeb6072c"></a>

### `_soft_body_set_space(body: RID, space: RID) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_set_space`. Контракт базового метода приведён ниже.

Назначает пространство данному мягкому телу (см. `space_create`).

<a id="entry-bc415e6ff22318"></a>

### `_soft_body_set_state(body: RID, state: int, variant: Variant) → void`

Модификаторы `virtual required`

Аргумент `state` · Перечисление `PhysicsServer3D.BodyState`

Обработчик операции `PhysicsServer3D.soft_body_set_state`. Контракт базового метода приведён ниже.

Устанавливает заданное состояние тела для заданного тела.
**Примечание:** Реализация физики Godot по умолчанию не поддерживает `BODY_STATE_LINEAR_VELOCITY`, `BODY_STATE_ANGULAR_VELOCITY`, `BODY_STATE_SLEEPING` или `BODY_STATE_CAN_SLEEP`.

<a id="entry-71033f90284650"></a>

### `_soft_body_set_total_mass(body: RID, total_mass: float) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_set_total_mass`. Контракт базового метода приведён ниже.

Устанавливает общую массу для данного мягкого тела.

<a id="entry-8c5a0c41c4b514"></a>

### `_soft_body_set_transform(body: RID, transform: Transform3D) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_set_transform`. Контракт базового метода приведён ниже.

Устанавливает глобальное преобразование заданного мягкого тела.

<a id="entry-ea6f93001d1490"></a>

### `_soft_body_update_rendering_server(body: RID, rendering_server_handler: PhysicsServer3DRenderingServerHandler) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.soft_body_update_rendering_server`. Контракт базового метода приведён ниже.

Запрашивает, чтобы физический сервер обновлял сервер рендеринга последними позициями точек заданного мягкого тела через интерфейс `rendering_server_handler`.

<a id="entry-e25768c7ca2aa8"></a>

### `_space_create() → RID`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.space_create`. Контракт базового метода приведён ниже.

Создает пространство. Пространство — это набор параметров для физического движка, которые можно назначить области или телу. Его можно назначить области с помощью `area_set_space` или телу с помощью `body_set_space`.

<a id="entry-fbc9877dc30790"></a>

### `_space_get_contact_count(space: RID) → int`

Модификаторы `virtual required const`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-93808eaf54d8fd"></a>

### `_space_get_contacts(space: RID) → PackedVector3Array`

Модификаторы `virtual required const`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-7bcef13c389a7e"></a>

### `_space_get_direct_state(space: RID) → PhysicsDirectSpaceState3D`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.space_get_direct_state`. Контракт базового метода приведён ниже.

Возвращает состояние пространства, [PhysicsDirectSpaceState3D](type-PhysicsDirectSpaceState3D.md). Этот объект можно использовать для создания запросов на столкновение/пересечение.

<a id="entry-0ccb32b17a9797"></a>

### `_space_get_param(space: RID, param: int) → float`

Модификаторы `virtual required const`

Аргумент `param` · Перечисление `PhysicsServer3D.SpaceParameter`

Обработчик операции `PhysicsServer3D.space_get_param`. Контракт базового метода приведён ниже.

Возвращает значение параметра пространства.

<a id="entry-847b81806ce146"></a>

### `_space_is_active(space: RID) → bool`

Модификаторы `virtual required const`

Обработчик операции `PhysicsServer3D.space_is_active`. Контракт базового метода приведён ниже.

Возвращает, активно ли пространство.

<a id="entry-6cb39f685717b3"></a>

### `_space_set_active(space: RID, active: bool) → void`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.space_set_active`. Контракт базового метода приведён ниже.

Отмечает пространство как активное. Не будет иметь эффекта, если не назначено области или телу.

<a id="entry-3b6d7d541bc209"></a>

### `_space_set_debug_contacts(space: RID, max_contacts: int) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-9b7570686c06ea"></a>

### `_space_set_param(space: RID, param: int, value: float) → void`

Модификаторы `virtual required`

Аргумент `param` · Перечисление `PhysicsServer3D.SpaceParameter`

Обработчик операции `PhysicsServer3D.space_set_param`. Контракт базового метода приведён ниже.

Устанавливает значение для параметра пространства. Список доступных параметров находится в константах `SpaceParameter`.

<a id="entry-a9f26f2a6c5bcd"></a>

### `_sphere_shape_create() → RID`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.sphere_shape_create`. Контракт базового метода приведён ниже.

Создает 3D сферическую форму на физическом сервере и возвращает [RID](type-RID.md), идентифицирующий ее. Используйте `shape_set_data` для установки радиуса сферы.

<a id="entry-dbd207638235a5"></a>

### `_step(step: float) → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-66583dcc9fae9d"></a>

### `_sync() → void`

Модификаторы `virtual required`

Точка входа реализации PhysicsServer3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-3eb4dc9362229a"></a>

### `_world_boundary_shape_create() → RID`

Модификаторы `virtual required`

Обработчик операции `PhysicsServer3D.world_boundary_shape_create`. Контракт базового метода приведён ниже.

Создает 3D форму границы мира на физическом сервере и возвращает [RID](type-RID.md), идентифицирующий ее. Используйте `shape_set_data` для установки свойств направления нормали и расстояния формы.

<a id="entry-824234bcb3b733"></a>

### `body_test_motion_is_excluding_body(body: RID) → bool`

[physics_server_3d_extension.cpp, строка 131](../source/servers/40e70433bb0a80.html#f5)

Модификаторы `const`

Проверяет, исключён ли заданный RID тела из текущего теста движения.

<a id="entry-672e86e4f7a963"></a>

### `body_test_motion_is_excluding_object(object: int) → bool`

[physics_server_3d_extension.cpp, строка 135](../source/servers/40e70433bb0a80.html#f6)

Модификаторы `const`

Проверяет, исключён ли объект с данным идентификатором из текущего теста движения.

## Реализация в исходниках

- [servers/physics_3d/physics_server_3d_extension.cpp](../source/servers/40e70433bb0a80.html)
- [servers/physics_3d/physics_server_3d_extension.h](../source/servers/1dc5e8175fd9d3.html)
