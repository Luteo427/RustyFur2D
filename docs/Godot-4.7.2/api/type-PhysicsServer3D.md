# PhysicsServer3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsServer3D.xml)

Серверный интерфейс для низкоуровневого доступа к трехмерной физике.

PhysicsServer3D — сервер, отвечающий за всю трехмерную физику. Он может напрямую создавать и управлять всеми физическими объектами:
- *пространство* — это автономный мир для моделирования физики. Оно содержит тела, области и сочленения. Его состояние может быть запрошено для получения информации о столкновениях и пересечениях, и можно изменить несколько параметров моделирования.
- *форма* — это геометрическая форма, такая как сфера, параллелепипед, цилиндр или многоугольник. Ее можно использовать для обнаружения столкновений, добавив ее к телу/области, возможно, с дополнительным преобразованием относительно начала координат тела/области. Тела/области могут иметь несколько (преобразованных) форм, добавленных к ним, и одна форма может быть добавлена к телам/областям несколько раз с различными локальными преобразованиями.
- *тело* — это физический объект, который может находиться в статическом, кинематическом или жестком режиме. Его состояние (такое как положение и скорость) можно запрашивать и обновлять. Обратный вызов интеграции силы может быть установлен для настройки физики тела.
- *область* - это область в пространстве, которая может использоваться для обнаружения тел и областей, входящих и выходящих из нее. Обратный вызов мониторинга тела может быть установлен для сообщения о входе/выходе форм тела, и аналогичным образом может быть установлен обратный вызов мониторинга области. Гравитация и демпфирование могут быть переопределены в области путем установки параметров области.
- *соединение* - это ограничение, либо между двумя телами, либо на одном теле относительно точки. Такие параметры, как смещение сочленения и остаточная длина пружинного соединения, могут быть скорректированы.
Физические объекты в [PhysicsServer3D](type-PhysicsServer3D.md) могут быть созданы и изменены независимо; они не должны быть привязаны к узлам в дереве сцены.
**Примечание:** Все узлы 3D-физики используют физический сервер внутренне. Добавление физического узла в дерево сцены приведет к созданию соответствующего физического объекта на физическом сервере. Узел твердого тела регистрирует обратный вызов, который обновляет преобразование узла с преобразованием соответствующего объекта тела на физическом сервере (каждое обновление физики). Узел области регистрирует обратный вызов, чтобы информировать узел области о перекрытиях с соответствующим объектом области на физическом сервере. Узел raycast запрашивает прямое состояние соответствующего пространства на физическом сервере.

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-f6ac94cf403371"></a>

### `area_add_shape(area: RID, shape: RID, transform: Transform3D = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0), disabled: bool = false) → void`

Добавляет форму к области вместе с матрицей преобразования. Формы обычно ссылаются по индексу, поэтому следует отслеживать, какая форма имеет заданный индекс.

<a id="entry-69174d56f82574"></a>

### `area_attach_object_instance_id(area: RID, id: int) → void`

Назначает область потомку [Object](type-Object.md), чтобы она могла существовать в дереве узлов.

<a id="entry-8adc0515dc92fe"></a>

### `area_clear_shapes(area: RID) → void`

Удаляет все фигуры из области. Фигуры не удаляются, поэтому их можно переназначить позже.

<a id="entry-e0c60abf460cb1"></a>

### `area_create() → RID`

Создает объект 3D-области на физическом сервере и возвращает [RID](type-RID.md), который его идентифицирует. Настройки по умолчанию для созданной области включают слой столкновений и маску, установленные на `1`, и `monitorable`, установленные на `false`.
Используйте `area_add_shape`, чтобы добавить к нему формы, используйте `area_set_transform`, чтобы задать его преобразование, и используйте `area_set_space`, чтобы добавить область в пространство. Если вы хотите, чтобы область была обнаруживаемой, используйте `area_set_monitorable`.

<a id="entry-c5a6210ed1175f"></a>

### `area_get_collision_layer(area: RID) → int`

Модификаторы `const`

Возвращает физический слой или слои, к которым принадлежит область.

<a id="entry-6f8fdbd9d96438"></a>

### `area_get_collision_mask(area: RID) → int`

Модификаторы `const`

Возвращает физический слой или слои, с которыми может контактировать область.

<a id="entry-9470bbf0bd2da7"></a>

### `area_get_object_instance_id(area: RID) → int`

Модификаторы `const`

Получает идентификатор экземпляра объекта, которому назначена область.

<a id="entry-87f10a92ee255c"></a>

### `area_get_param(area: RID, param: int) → Variant`

Модификаторы `const`

Аргумент `param` · Перечисление `PhysicsServer3D.AreaParameter`

Возвращает значение параметра области. Список доступных параметров находится в константах `AreaParameter`.

<a id="entry-921b9997e1433a"></a>

### `area_get_shape(area: RID, shape_idx: int) → RID`

Модификаторы `const`

Возвращает [RID](type-RID.md) n-й формы области.

<a id="entry-a9a49f637466e8"></a>

### `area_get_shape_count(area: RID) → int`

Модификаторы `const`

Возвращает количество фигур, назначенных области.

<a id="entry-d6ebb8ff64ba4e"></a>

### `area_get_shape_transform(area: RID, shape_idx: int) → Transform3D`

Модификаторы `const`

Возвращает матрицу преобразования фигуры внутри области.

<a id="entry-f255417f0ea82b"></a>

### `area_get_space(area: RID) → RID`

Модификаторы `const`

Возвращает пространство, назначенное области.

<a id="entry-bcf0050f4aa379"></a>

### `area_get_transform(area: RID) → Transform3D`

Модификаторы `const`

Возвращает матрицу преобразования для области.

<a id="entry-166fde13738c74"></a>

### `area_remove_shape(area: RID, shape_idx: int) → void`

Удаляет фигуру из области. Она не удаляет фигуру, поэтому ее можно назначить повторно позже.

<a id="entry-ce22d546bc9380"></a>

### `area_set_area_monitor_callback(area: RID, callback: Callable) → void`

Устанавливает обратный вызов монитора области. Этот обратный вызов будет вызван, когда любая другая (форма) области входит или выходит из (формы) заданной области, и должен принимать следующие пять параметров:
1. целое число `status`: либо `AREA_BODY_ADDED` или `AREA_BODY_REMOVED` в зависимости от того, вошла или вышла из области форма другой области,
2. [RID](type-RID.md) `area_rid`: [RID](type-RID.md) другой области, которая вошла или вышла из области,
3. целое число `instance_id`: `ObjectID`, прикрепленный к другой области,
4. целое число `area_shape_idx`: индекс формы другой области, которая вошла или вышла из области,
5. целое число `self_shape_idx`: индекс формы области, в которую вошла или вышла другая область.
Подсчитывая (или отслеживая) входящие и выходящие фигуры, можно определить, входит ли область (со всеми ее фигурами) в первый раз или выходит в последний раз.

<a id="entry-45a2a711e5ad46"></a>

### `area_set_collision_layer(area: RID, layer: int) → void`

Назначает область одному или нескольким физическим слоям.

<a id="entry-4ab3cb4c119f7b"></a>

### `area_set_collision_mask(area: RID, mask: int) → void`

Устанавливает, какие физические слои будет отслеживать область.

<a id="entry-60fe1b770b5752"></a>

### `area_set_monitor_callback(area: RID, callback: Callable) → void`

Устанавливает обратный вызов монитора тела области. Этот обратный вызов будет вызван, когда любое другое (форма) тело входит или выходит (форма) из заданной области, и должен принимать следующие пять параметров:
1. целое число `status`: либо `AREA_BODY_ADDED` или `AREA_BODY_REMOVED` в зависимости от того, вошла или вышла из области другая форма тела,
2. [RID](type-RID.md) `body_rid`: [RID](type-RID.md) тела, которое вошло или вышло из области,
3. целое число `instance_id`: `ObjectID`, прикрепленный к телу,
4. целое число `body_shape_idx`: индекс формы тела, которое вошло или вышло из области,
5. целое число `self_shape_idx`: индекс формы области, в которую тело вошло или вышло. 
Подсчитывая (или отслеживая) входящие и выходящие формы, можно определить, входит ли тело (со всеми его формами) в первый раз или выходит в последний раз.

<a id="entry-b430d31f3034a6"></a>

### `area_set_monitorable(area: RID, monitorable: bool) → void`

Устанавливает, могут ли другие наблюдающие области обнаруживать эту область.

<a id="entry-e1bcb3aba042a0"></a>

### `area_set_param(area: RID, param: int, value: Variant) → void`

Аргумент `param` · Перечисление `PhysicsServer3D.AreaParameter`

Устанавливает значение параметра области. Список доступных параметров находится в константах `AreaParameter`.

<a id="entry-3d82214c19bdbf"></a>

### `area_set_ray_pickable(area: RID, enable: bool) → void`

Позволяет выбирать объекты с помощью лучей.

<a id="entry-466e02550ab0e9"></a>

### `area_set_shape(area: RID, shape_idx: int, shape: RID) → void`

Заменяет заданную форму области другой. Старая форма выбирается по ее индексу, новая — по ее [RID](type-RID.md).

<a id="entry-c4f5b6c5d81e32"></a>

### `area_set_shape_disabled(area: RID, shape_idx: int, disabled: bool) → void`

Переключает участие формы с указанным индексом в столкновениях и пересечениях области. Форма остаётся в списке области.

<a id="entry-0bb116f5ba85fe"></a>

### `area_set_shape_transform(area: RID, shape_idx: int, transform: Transform3D) → void`

Задает матрицу преобразования для формы области.

<a id="entry-7d03d7ea8ddaa1"></a>

### `area_set_space(area: RID, space: RID) → void`

Назначает пространство области.

<a id="entry-c5d6d4ac55431f"></a>

### `area_set_transform(area: RID, transform: Transform3D) → void`

Задает матрицу преобразования для области.

<a id="entry-2e9457185c58a6"></a>

### `body_add_collision_exception(body: RID, excepted_body: RID) → void`

Добавляет тело в список тел, освобожденных от столкновений.

<a id="entry-c213d428770b73"></a>

### `body_add_constant_central_force(body: RID, force: Vector3) → void`

Добавляет постоянную направленную силу, не влияя на вращение, которая продолжает применяться с течением времени, пока не будет очищена с помощью `body_set_constant_force(body, Vector3(0, 0, 0))`.
Это эквивалентно использованию `body_add_constant_force` в центре масс тела.

<a id="entry-692a7822501a6d"></a>

### `body_add_constant_force(body: RID, force: Vector3, position: Vector3 = Vector3(0, 0, 0)) → void`

Добавляет к телу постоянную позиционную силу, которая продолжает применяться с течением времени, пока не будет очищена с помощью `body_set_constant_force(body, Vector3(0, 0, 0))`.
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-4de628060be038"></a>

### `body_add_constant_torque(body: RID, torque: Vector3) → void`

Добавляет постоянную вращательную силу, не влияя на положение, которая продолжает применяться с течением времени, пока не будет очищена с помощью `body_set_constant_torque(body, Vector3(0, 0, 0))`.

<a id="entry-44623a72ea19c3"></a>

### `body_add_shape(body: RID, shape: RID, transform: Transform3D = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0), disabled: bool = false) → void`

Добавляет форму к телу вместе с матрицей преобразования. Формы обычно ссылаются по их индексу, поэтому следует отслеживать, какая форма имеет заданный индекс.

<a id="entry-8b2030d9670584"></a>

### `body_apply_central_force(body: RID, force: Vector3) → void`

Применяет направленную силу, не влияя на вращение. Сила зависит от времени и должна применяться при каждом обновлении физики.
Это эквивалентно использованию `body_apply_force` в центре масс тела.

<a id="entry-fd64678efa15a6"></a>

### `body_apply_central_impulse(body: RID, impulse: Vector3) → void`

Применяет направленный импульс, не влияя на вращение.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
Это эквивалентно использованию `body_apply_impulse` в центре масс тела.

<a id="entry-b0138a8d50bbbe"></a>

### `body_apply_force(body: RID, force: Vector3, position: Vector3 = Vector3(0, 0, 0)) → void`

Применяет позиционированную силу к телу. Сила зависит от времени и должна применяться при каждом обновлении физики.
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-a8f518e9824b24"></a>

### `body_apply_impulse(body: RID, impulse: Vector3, position: Vector3 = Vector3(0, 0, 0)) → void`

Применяет позиционированный импульс к телу.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-a033c2faa1f279"></a>

### `body_apply_torque(body: RID, torque: Vector3) → void`

Применяет вращательную силу, не влияя на положение. Сила зависит от времени и должна применяться при каждом обновлении физики.

<a id="entry-2adc2963813baf"></a>

### `body_apply_torque_impulse(body: RID, impulse: Vector3) → void`

Применяет вращательный импульс к телу, не влияя на положение.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").

<a id="entry-829ab3b1862282"></a>

### `body_attach_object_instance_id(body: RID, id: int) → void`

Назначает область потомку [Object](type-Object.md), чтобы она могла существовать в дереве узлов.

<a id="entry-aa71789c8dc134"></a>

### `body_clear_shapes(body: RID) → void`

Удаляет все формы из тела.

<a id="entry-a5b95e3708b669"></a>

### `body_create() → RID`

Создает объект 3D-тела на физическом сервере и возвращает [RID](type-RID.md), который его идентифицирует. Настройки по умолчанию для созданной области включают слой столкновения и маску, установленные на `1`, и режим тела, установленный на `BODY_MODE_RIGID`.
Используйте `body_add_shape`, чтобы добавить к нему формы, используйте `body_set_state`, чтобы задать его преобразование, и используйте `body_set_space`, чтобы добавить тело в пространство.

<a id="entry-2c61dcd4b7eab9"></a>

### `body_get_collision_layer(body: RID) → int`

Модификаторы `const`

Возвращает физический слой или слои, к которым принадлежит тело.

<a id="entry-a7a145c6c28ce1"></a>

### `body_get_collision_mask(body: RID) → int`

Модификаторы `const`

Возвращает физический слой или слои, с которыми может сталкиваться тело.

<a id="entry-24000b00478ec0"></a>

### `body_get_collision_priority(body: RID) → float`

Модификаторы `const`

Возвращает приоритет столкновения тела.

<a id="entry-53931a1478ebc3"></a>

### `body_get_constant_force(body: RID) → Vector3`

Модификаторы `const`

Возвращает общие постоянные позиционные силы тела, применяемые во время каждого обновления физики.
См. `body_add_constant_force` и `body_add_constant_central_force`.

<a id="entry-13dd78af205e33"></a>

### `body_get_constant_torque(body: RID) → Vector3`

Модификаторы `const`

Возвращает общие постоянные вращательные силы тела, применяемые во время каждого обновления физики.
См. `body_add_constant_torque`.

<a id="entry-aad84cbd5f2cb9"></a>

### `body_get_direct_state(body: RID) → PhysicsDirectBodyState3D`

Возвращает [PhysicsDirectBodyState3D](type-PhysicsDirectBodyState3D.md) тела. Возвращает `null`, если тело уничтожено или удалено из физического пространства.

<a id="entry-249fad725ac708"></a>

### `body_get_max_contacts_reported(body: RID) → int`

Модификаторы `const`

Возвращает максимальное количество контактов, которые могут быть сообщены. См. `body_set_max_contacts_reported`.

<a id="entry-06a817387e3a07"></a>

### `body_get_mode(body: RID) → int`

Модификаторы `const`

Перечисление результата `PhysicsServer3D.BodyMode`

Возвращает режим тела.

<a id="entry-7b0ee443aa588a"></a>

### `body_get_object_instance_id(body: RID) → int`

Модификаторы `const`

Получает идентификатор экземпляра объекта, которому назначена область.

<a id="entry-07b28a60686181"></a>

### `body_get_param(body: RID, param: int) → Variant`

Модификаторы `const`

Аргумент `param` · Перечисление `PhysicsServer3D.BodyParameter`

Возвращает значение параметра тела. Список доступных параметров находится в константах `BodyParameter`.

<a id="entry-d5b85ea1100ea6"></a>

### `body_get_shape(body: RID, shape_idx: int) → RID`

Модификаторы `const`

Возвращает [RID](type-RID.md) n-й формы тела.

<a id="entry-729c7b983feb7b"></a>

### `body_get_shape_count(body: RID) → int`

Модификаторы `const`

Возвращает количество фигур, назначенных телу.

<a id="entry-1e62ab840d2de8"></a>

### `body_get_shape_transform(body: RID, shape_idx: int) → Transform3D`

Модификаторы `const`

Возвращает матрицу преобразования формы тела.

<a id="entry-a9bf2fc0a3175c"></a>

### `body_get_space(body: RID) → RID`

Модификаторы `const`

Возвращает [RID](type-RID.md) пространства, назначенного телу.

<a id="entry-2bd6f250ba3e0d"></a>

### `body_get_state(body: RID, state: int) → Variant`

Модификаторы `const`

Аргумент `state` · Перечисление `PhysicsServer3D.BodyState`

Возвращает состояние тела.

<a id="entry-23b4f96355a604"></a>

### `body_is_axis_locked(body: RID, axis: int) → bool`

Модификаторы `const`

Аргумент `axis` · Перечисление `PhysicsServer3D.BodyAxis`

Возвращает состояние блокировки выбранной оси поступательного или вращательного движения тела.

<a id="entry-2446872c0d37d4"></a>

### `body_is_continuous_collision_detection_enabled(body: RID) → bool`

Модификаторы `const`

Если `true`, включен режим непрерывного обнаружения столкновений.

<a id="entry-253b4700e72f52"></a>

### `body_is_omitting_force_integration(body: RID) → bool`

Модификаторы `const`

Возвращает `true`, если тело пропускает стандартную интеграцию силы. См. `body_set_omit_force_integration`.

<a id="entry-08c0b476c9d5a3"></a>

### `body_remove_collision_exception(body: RID, excepted_body: RID) → void`

Удаляет тело из списка тел, освобожденных от столкновений.
Непрерывное обнаружение столкновений пытается предсказать, где движущееся тело столкнется, вместо того, чтобы перемещать его и корректировать его движение в случае столкновения.

<a id="entry-fdb0ac1ba7d725"></a>

### `body_remove_shape(body: RID, shape_idx: int) → void`

Удаляет форму из тела. Сама форма не удаляется, поэтому ее можно использовать повторно.

<a id="entry-0f44a645be6ae3"></a>

### `body_reset_mass_properties(body: RID) → void`

Восстанавливает инерцию и центр масс по умолчанию на основе форм, чтобы отменить любые пользовательские значения, ранее установленные с помощью `body_set_param`.

<a id="entry-5e2113b8e0a15e"></a>

### `body_set_axis_lock(body: RID, axis: int, lock: bool) → void`

Аргумент `axis` · Перечисление `PhysicsServer3D.BodyAxis`

Устанавливает блокировку движения тела по выбранной линейной или угловой оси.

<a id="entry-83eb1023fbd2e6"></a>

### `body_set_axis_velocity(body: RID, axis_velocity: Vector3) → void`

Устанавливает скорость оси. Скорость в данной векторной оси будет установлена как заданная длина вектора. Это полезно для поведения прыжка.

<a id="entry-924b3a658ac175"></a>

### `body_set_collision_layer(body: RID, layer: int) → void`

Устанавливает физический слой или слои, к которым принадлежит тело.

<a id="entry-899916dab7c6db"></a>

### `body_set_collision_mask(body: RID, mask: int) → void`

Устанавливает физический слой или слои, с которыми может сталкиваться тело.

<a id="entry-99a0920248c291"></a>

### `body_set_collision_priority(body: RID, priority: float) → void`

Устанавливает приоритет столкновения тела.

<a id="entry-222ca6c976035f"></a>

### `body_set_constant_force(body: RID, force: Vector3) → void`

Устанавливает общие постоянные позиционные силы тела, применяемые во время каждого обновления физики.
См. `body_add_constant_force` и `body_add_constant_central_force`.

<a id="entry-2b7e8d2ee055c9"></a>

### `body_set_constant_torque(body: RID, torque: Vector3) → void`

Устанавливает общие постоянные вращательные силы тела, применяемые во время каждого обновления физики.
См. `body_add_constant_torque`.

<a id="entry-c8a5d384719543"></a>

### `body_set_enable_continuous_collision_detection(body: RID, enable: bool) → void`

Если `true`, режим непрерывного обнаружения столкновений включен.
Непрерывное обнаружение столкновений пытается предсказать, где движущееся тело столкнется, вместо того, чтобы перемещать его и корректировать его движение в случае столкновения.

<a id="entry-1c4edb7179ecfb"></a>

### `body_set_force_integration_callback(body: RID, callable: Callable, userdata: Variant = null) → void`

Устанавливает функцию обратного вызова интегрирования силы тела на `callable`. Используйте пустой [Callable](type-Callable.md) (`Callable()`), чтобы очистить пользовательский обратный вызов.
Функция `callable` будет вызываться каждый физический тик перед стандартным интегрированием силы (см. `body_set_omit_force_integration`). Ее можно использовать, например, для обновления линейной и угловой скорости тела на основе контакта с другими телами.
Если `userdata` не является `null`, функция `callable` должна принимать следующие два параметра:
1. `state`: [PhysicsDirectBodyState3D](type-PhysicsDirectBodyState3D.md), используемый для получения и изменения состояния тела,
2. `userdata`: [Variant](type-Variant.md); ее значением будет `userdata`, переданный в этот метод.
Если `userdata` равен `null`, то `callable` должен принимать только параметр `state`.

<a id="entry-9fbac8595a9e6b"></a>

### `body_set_max_contacts_reported(body: RID, amount: int) → void`

Устанавливает максимальное количество контактов для отчета. Органы могут вести журнал контактов с другими органами. Это включается путем установки максимального количества сообщаемых контактов на число больше 0.

<a id="entry-8a9247b094d94d"></a>

### `body_set_mode(body: RID, mode: int) → void`

Аргумент `mode` · Перечисление `PhysicsServer3D.BodyMode`

Устанавливает режим тела.

<a id="entry-1c00ed0e603bd9"></a>

### `body_set_omit_force_integration(body: RID, enable: bool) → void`

Устанавливает, будет ли тело пропускать стандартную интеграцию силы. Если `enable` равно `true`, тело не будет автоматически использовать приложенные силы, крутящие моменты и демпфирование для обновления линейной и угловой скорости тела. В этом случае `body_set_force_integration_callback` можно использовать для ручного обновления линейной и угловой скорости.
Этот метод вызывается, когда задано свойство `RigidBody3D.custom_integrator`.

<a id="entry-ada0103abaf9ae"></a>

### `body_set_param(body: RID, param: int, value: Variant) → void`

Аргумент `param` · Перечисление `PhysicsServer3D.BodyParameter`

Устанавливает параметр тела. Список доступных параметров находится в константах `BodyParameter`.

<a id="entry-ca960cb4280c49"></a>

### `body_set_ray_pickable(body: RID, enable: bool) → void`

Устанавливает возможность выбора тела лучами, если установлен `enable`.

<a id="entry-6586b34f357c76"></a>

### `body_set_shape(body: RID, shape_idx: int, shape: RID) → void`

Заменяет заданную форму тела другой. Старая форма выбирается по ее индексу, новая — по ее [RID](type-RID.md).

<a id="entry-403da5e39cfc19"></a>

### `body_set_shape_disabled(body: RID, shape_idx: int, disabled: bool) → void`

Включает или отключает форму тела по её индексу в списке форм.

<a id="entry-0e07ab2dbf6de3"></a>

### `body_set_shape_transform(body: RID, shape_idx: int, transform: Transform3D) → void`

Задает матрицу преобразования для формы тела.

<a id="entry-b0b951a4f425a4"></a>

### `body_set_space(body: RID, space: RID) → void`

Назначает пространство телу (см. `space_create`).

<a id="entry-d794783e12c30e"></a>

### `body_set_state(body: RID, state: int, value: Variant) → void`

Аргумент `state` · Перечисление `PhysicsServer3D.BodyState`

Устанавливает состояние тела.

<a id="entry-fa3d8eef24d07a"></a>

### `body_set_state_sync_callback(body: RID, callable: Callable) → void`

Устанавливает функцию обратного вызова синхронизации состояния тела на `callable`. Используйте пустой [Callable](type-Callable.md) (`Callable()`), чтобы очистить обратный вызов.
Функция `callable` будет вызываться каждый физический кадр, предполагая, что тело было активно во время предыдущего физического тика, и может использоваться для получения последнего состояния с физического сервера.
Функция `callable` должна принимать следующие параметры:
1. `state`: [PhysicsDirectBodyState3D](type-PhysicsDirectBodyState3D.md), используемый для получения состояния тела.

<a id="entry-d0293c21df1df5"></a>

### `body_test_motion(body: RID, parameters: PhysicsTestMotionParameters3D, result: PhysicsTestMotionResult3D = null) → bool`

Возвращает `true`, если столкновение возникнет в результате движения по вектору движения из заданной точки в пространстве. [PhysicsTestMotionParameters3D](type-PhysicsTestMotionParameters3D.md) передается для установки параметров движения. [PhysicsTestMotionResult3D](type-PhysicsTestMotionResult3D.md) может быть передан для возврата дополнительной информации.

<a id="entry-5f67d2b08adebf"></a>

### `box_shape_create() → RID`

Создает 3D форму параллелепипеда на физическом сервере и возвращает [RID](type-RID.md), который ее идентифицирует. Используйте `shape_set_data` для установки половинных границ параллелепипеда.

<a id="entry-d15d3e405e9f31"></a>

### `capsule_shape_create() → RID`

Создает 3D капсулообразную форму на физическом сервере и возвращает [RID](type-RID.md), идентифицирующий ее. Используйте `shape_set_data` для установки высоты и радиуса капсулы.

<a id="entry-d0ca73be8d577e"></a>

### `concave_polygon_shape_create() → RID`

Создает 3D вогнутую многоугольную фигуру на физическом сервере и возвращает [RID](type-RID.md), идентифицирующий ее. Используйте `shape_set_data` для задания треугольников вогнутого многоугольника.

<a id="entry-9ba9cd80c59926"></a>

### `cone_twist_joint_get_param(joint: RID, param: int) → float`

Модификаторы `const`

Аргумент `param` · Перечисление `PhysicsServer3D.ConeTwistJointParam`

Получает параметр конусного скручивающего соединения (twist joint).

<a id="entry-c50089cde3174e"></a>

### `cone_twist_joint_set_param(joint: RID, param: int, value: float) → void`

Аргумент `param` · Перечисление `PhysicsServer3D.ConeTwistJointParam`

Устанавливает параметр конусного скручивания (twist joint).

<a id="entry-b65bed24608917"></a>

### `convex_polygon_shape_create() → RID`

Создает 3D выпуклую многоугольную фигуру на физическом сервере и возвращает [RID](type-RID.md), идентифицирующий ее. Используйте `shape_set_data` для установки точек выпуклого многоугольника.

<a id="entry-41d1980752624e"></a>

### `custom_shape_create() → RID`

Создает пользовательскую фигуру в физическом сервере и возвращает [RID](type-RID.md), который ее идентифицирует. Используйте `shape_set_data` для установки данных фигуры.
**Примечание:** Встроенные физические серверы не поддерживают пользовательские фигуры, поэтому вызов этого метода всегда приводит к ошибке при использовании Godot Physics или Jolt Physics. Пользовательские физические серверы, реализованные как GDExtensions, могут поддерживать пользовательские фигуры.

<a id="entry-5e38da847baa8b"></a>

### `cylinder_shape_create() → RID`

Создает 3D цилиндрическую форму на физическом сервере и возвращает [RID](type-RID.md), который ее идентифицирует. Используйте `shape_set_data` для установки высоты и радиуса цилиндра.

<a id="entry-32a8063c42b8b4"></a>

### `free_rid(rid: RID) → void`

Уничтожает любой из объектов, созданных PhysicsServer3D. Если переданный [RID](type-RID.md) не является одним из объектов, которые могут быть созданы PhysicsServer3D, на консоль будет отправлена ошибка.

<a id="entry-39f04ce6d3b2d5"></a>

### `generic_6dof_joint_get_flag(joint: RID, axis: int, flag: int) → bool`

Модификаторы `const`

Аргумент `axis` · Перечисление `Vector3.Axis`

Аргумент `flag` · Перечисление `PhysicsServer3D.G6DOFJointAxisFlag`

Возвращает значение универсального флага соединения 6DOF.

<a id="entry-a4ea75c101097f"></a>

### `generic_6dof_joint_get_param(joint: RID, axis: int, param: int) → float`

Модификаторы `const`

Аргумент `axis` · Перечисление `Vector3.Axis`

Аргумент `param` · Перечисление `PhysicsServer3D.G6DOFJointAxisParam`

Возвращает значение универсального параметра соединения 6DOF.

<a id="entry-e3a3c5810d1f73"></a>

### `generic_6dof_joint_set_flag(joint: RID, axis: int, flag: int, enable: bool) → void`

Аргумент `axis` · Перечисление `Vector3.Axis`

Аргумент `flag` · Перечисление `PhysicsServer3D.G6DOFJointAxisFlag`

Устанавливает значение заданного универсального флага соединения 6DOF.

<a id="entry-9ca3bfb07a7420"></a>

### `generic_6dof_joint_set_param(joint: RID, axis: int, param: int, value: float) → void`

Аргумент `axis` · Перечисление `Vector3.Axis`

Аргумент `param` · Перечисление `PhysicsServer3D.G6DOFJointAxisParam`

Устанавливает значение заданного универсального параметра соединения 6DOF.

<a id="entry-e6479504dd2439"></a>

### `get_process_info(process_info: int) → int`

Аргумент `process_info` · Перечисление `PhysicsServer3D.ProcessInfo`

Возвращает значение состояния физического движка, заданное `process_info`.

<a id="entry-507b5917f1cc25"></a>

### `heightmap_shape_create() → RID`

Создает 3D карту высот на физическом сервере и возвращает [RID](type-RID.md), который ее идентифицирует. Используйте `shape_set_data` для установки данных карты высот.

<a id="entry-bf6ccc2df44b3f"></a>

### `hinge_joint_get_flag(joint: RID, flag: int) → bool`

Модификаторы `const`

Аргумент `flag` · Перечисление `PhysicsServer3D.HingeJointFlag`

Получает флаг шарнирного соединения.

<a id="entry-bf0afea7ada853"></a>

### `hinge_joint_get_param(joint: RID, param: int) → float`

Модификаторы `const`

Аргумент `param` · Перечисление `PhysicsServer3D.HingeJointParam`

Получает параметр шарнирного соединения.

<a id="entry-da612127b5d717"></a>

### `hinge_joint_set_flag(joint: RID, flag: int, enabled: bool) → void`

Аргумент `flag` · Перечисление `PhysicsServer3D.HingeJointFlag`

Устанавливает флаг шарнирного соединения.

<a id="entry-eacd17b9354908"></a>

### `hinge_joint_set_param(joint: RID, param: int, value: float) → void`

Аргумент `param` · Перечисление `PhysicsServer3D.HingeJointParam`

Устанавливает параметр шарнирного соединения.

<a id="entry-7a0be944c47006"></a>

### `joint_clear(joint: RID) → void`

Сбрасывает конкретный тип соединения. RID остаётся доступен для последующей настройки соединения.

<a id="entry-2aa2d175201128"></a>

### `joint_create() → RID`

Создаёт дескриптор соединения. Затем соответствующий joint_make_* задаёт тип ограничения и участвующие тела.

<a id="entry-c08a235715434d"></a>

### `joint_disable_collisions_between_bodies(joint: RID, disable: bool) → void`

Устанавливает, будут ли тела, прикрепленные к [Joint3D](type-Joint3D.md), сталкиваться друг с другом.

<a id="entry-367af305670389"></a>

### `joint_get_solver_priority(joint: RID) → int`

Модификаторы `const`

Получает значение приоритета Joint3D.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот метод всегда возвращает `1` при использовании Jolt Physics, поскольку он не поддерживает приоритет решателя соединений.

<a id="entry-3a3606d75dfd29"></a>

### `joint_get_type(joint: RID) → int`

Модификаторы `const`

Перечисление результата `PhysicsServer3D.JointType`

Возвращает тип Joint3D.

<a id="entry-a0ec626495ac75"></a>

### `joint_is_disabled_collisions_between_bodies(joint: RID) → bool`

Модификаторы `const`

Возвращает, будут ли тела, прикрепленные к [Joint3D](type-Joint3D.md), сталкиваться друг с другом.

<a id="entry-e2b854bf6c8bbc"></a>

### `joint_make_cone_twist(joint: RID, body_A: RID, local_ref_A: Transform3D, body_B: RID, local_ref_B: Transform3D) → void`

Настраивает соединение типа cone-twist для двух тел, используя локальные системы координат. Оно ограничивает наклон и скручивание.

<a id="entry-cd7fe950940cb6"></a>

### `joint_make_generic_6dof(joint: RID, body_A: RID, local_ref_A: Transform3D, body_B: RID, local_ref_B: Transform3D) → void`

Сделайте шарнир универсальным с шестью степенями свободы (6DOF). Используйте `generic_6dof_joint_set_flag` и `generic_6dof_joint_set_param` для установки флагов и параметров шарнира соответственно.

<a id="entry-e941fe24afce02"></a>

### `joint_make_hinge(joint: RID, body_A: RID, hinge_A: Transform3D, body_B: RID, hinge_B: Transform3D) → void`

Настраивает шарнирное соединение с вращением вокруг оси, заданной локальными системами координат.

<a id="entry-26f91e7de9bc14"></a>

### `joint_make_pin(joint: RID, body_A: RID, local_A: Vector3, body_B: RID, local_B: Vector3) → void`

Соединяет две локальные опорные точки, сохраняя возможность относительного вращения тел.

<a id="entry-10cee3e001d901"></a>

### `joint_make_slider(joint: RID, body_A: RID, local_ref_A: Transform3D, body_B: RID, local_ref_B: Transform3D) → void`

Настраивает соединение с направляющей по локальным системам координат участвующих тел.

<a id="entry-ee1df47ddb6dac"></a>

### `joint_set_solver_priority(joint: RID, priority: int) → void`

Устанавливает значение приоритета Joint3D.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот метод не работает при использовании Jolt Physics, поскольку он не поддерживает приоритет решателя соединений.

<a id="entry-6791914a82e47f"></a>

### `pin_joint_get_local_a(joint: RID) → Vector3`

Модификаторы `const`

Возвращает положение сустава в локальном пространстве тела a сустава.

<a id="entry-660c8b3900c1a3"></a>

### `pin_joint_get_local_b(joint: RID) → Vector3`

Модификаторы `const`

Возвращает положение сочленения в локальном пространстве тела b сочленения.

<a id="entry-a338a8b7c2b30d"></a>

### `pin_joint_get_param(joint: RID, param: int) → float`

Модификаторы `const`

Аргумент `param` · Перечисление `PhysicsServer3D.PinJointParam`

Получает параметр штифтового соединения (pin joint).

<a id="entry-c9ae7fc031c229"></a>

### `pin_joint_set_local_a(joint: RID, local_A: Vector3) → void`

Устанавливает положение сустава в локальном пространстве тела a сустава.

<a id="entry-272971de996ccd"></a>

### `pin_joint_set_local_b(joint: RID, local_B: Vector3) → void`

Устанавливает положение сустава в локальном пространстве тела b сустава.

<a id="entry-f60db7c04062c3"></a>

### `pin_joint_set_param(joint: RID, param: int, value: float) → void`

Аргумент `param` · Перечисление `PhysicsServer3D.PinJointParam`

Устанавливает параметр штифтового соединения.

<a id="entry-72f318f26d712b"></a>

### `separation_ray_shape_create() → RID`

Создает 3D форму разделительного луча на физическом сервере и возвращает [RID](type-RID.md), который ее идентифицирует. Используйте `shape_set_data` для установки свойств `length` и `slide_on_slope` формы.

<a id="entry-81f6bc059fd77b"></a>

### `set_active(active: bool) → void`

Активирует или деактивирует 3D физический движок.

<a id="entry-9b93f68cc0dbb8"></a>

### `shape_get_data(shape: RID) → Variant`

Модификаторы `const`

Возвращает данные о форме, которые определяют её конфигурацию, например, полуграницы прямоугольника или треугольники вогнутой (тримешной) фигуры. Точный формат этих данных в каждом случае см. в `shape_set_data`.

<a id="entry-f98885bf232837"></a>

### `shape_get_margin(shape: RID) → float`

Модификаторы `const`

Возвращает границу столкновения для формы.
**Примечание:** Это не используется в Godot Physics, поэтому всегда будет возвращать `0`.

<a id="entry-83f283ed83484a"></a>

### `shape_get_type(shape: RID) → int`

Модификаторы `const`

Перечисление результата `PhysicsServer3D.ShapeType`

Возвращает тип фигуры.

<a id="entry-191513dcbd57b7"></a>

### `shape_set_data(shape: RID, data: Variant) → void`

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

<a id="entry-c327a47e817930"></a>

### `shape_set_margin(shape: RID, margin: float) → void`

Устанавливает границу столкновения для формы.
**Примечание:** Это не используется в Godot Physics.

<a id="entry-a0063757b10fba"></a>

### `slider_joint_get_param(joint: RID, param: int) → float`

Модификаторы `const`

Аргумент `param` · Перечисление `PhysicsServer3D.SliderJointParam`

Получает параметр скользящего соединения.

<a id="entry-b2446d59ec9b94"></a>

### `slider_joint_set_param(joint: RID, param: int, value: float) → void`

Аргумент `param` · Перечисление `PhysicsServer3D.SliderJointParam`

Получает параметр скользящего соединения.

<a id="entry-45bc0d84045a4c"></a>

### `soft_body_add_collision_exception(body: RID, body_b: RID) → void`

Добавляет указанное тело в список тел, освобожденных от столкновений.

<a id="entry-43f94da883720f"></a>

### `soft_body_apply_central_force(body: RID, force: Vector3) → void`

Распределяет и применяет силу ко всем точкам. Сила зависит от времени и должна применяться при каждом обновлении физики.

<a id="entry-d503c88473b62c"></a>

### `soft_body_apply_central_impulse(body: RID, impulse: Vector3) → void`

Распределяет и применяет импульс ко всем точкам.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").

<a id="entry-091bc63c4b3dc4"></a>

### `soft_body_apply_point_force(body: RID, point_index: int, force: Vector3) → void`

Прикладывает силу к точке. Сила зависит от времени и должна применяться при каждом обновлении физики.

<a id="entry-63ef6caef73c53"></a>

### `soft_body_apply_point_impulse(body: RID, point_index: int, impulse: Vector3) → void`

Применяет импульс к точке.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").

<a id="entry-e5cc78f947a75f"></a>

### `soft_body_create() → RID`

Создает новое мягкое тело и возвращает его внутренний [RID](type-RID.md).

<a id="entry-8d0323a80b9cbe"></a>

### `soft_body_get_bounds(body: RID) → AABB`

Модификаторы `const`

Возвращает границы заданного мягкого тела в глобальных координатах.

<a id="entry-8ea9cf0b389088"></a>

### `soft_body_get_collision_layer(body: RID) → int`

Модификаторы `const`

Возвращает физический слой или слои, к которым принадлежит заданное мягкое тело.

<a id="entry-f11a601be2d69b"></a>

### `soft_body_get_collision_mask(body: RID) → int`

Модификаторы `const`

Возвращает физический слой или слои, с которыми может сталкиваться заданное мягкое тело.

<a id="entry-cb4c9df7421c5a"></a>

### `soft_body_get_damping_coefficient(body: RID) → float`

Модификаторы `const`

Возвращает коэффициент затухания заданного мягкого тела.

<a id="entry-008b966127764d"></a>

### `soft_body_get_drag_coefficient(body: RID) → float`

Модификаторы `const`

Возвращает коэффициент сопротивления заданного мягкого тела.

<a id="entry-a5a5325525c45a"></a>

### `soft_body_get_linear_stiffness(body: RID) → float`

Модификаторы `const`

Возвращает линейную жесткость заданного мягкого тела.

<a id="entry-5337a13b9476c5"></a>

### `soft_body_get_point_global_position(body: RID, point_index: int) → Vector3`

Модификаторы `const`

Возвращает текущее положение заданной точки мягкого тела в глобальных координатах.

<a id="entry-719b6e78a65c81"></a>

### `soft_body_get_pressure_coefficient(body: RID) → float`

Модификаторы `const`

Возвращает коэффициент давления заданного мягкого тела.

<a id="entry-5107f5e21ba129"></a>

### `soft_body_get_shrinking_factor(body: RID) → float`

Модификаторы `const`

Возвращает коэффициент сжатия заданного мягкого тела (soft body).

<a id="entry-6d32372aec3ab7"></a>

### `soft_body_get_simulation_precision(body: RID) → int`

Модификаторы `const`

Возвращает точность моделирования заданного мягкого тела.

<a id="entry-a534c6dc7d6dd2"></a>

### `soft_body_get_space(body: RID) → RID`

Модификаторы `const`

Возвращает [RID](type-RID.md) пространства, назначенного данному мягкому телу.

<a id="entry-6100868bb5dbdd"></a>

### `soft_body_get_state(body: RID, state: int) → Variant`

Модификаторы `const`

Аргумент `state` · Перечисление `PhysicsServer3D.BodyState`

Возвращает заданное состояние мягкого тела.
**Примечание:** Реализация физики Godot по умолчанию не поддерживает `BODY_STATE_LINEAR_VELOCITY`, `BODY_STATE_ANGULAR_VELOCITY`, `BODY_STATE_SLEEPING` или `BODY_STATE_CAN_SLEEP`.

<a id="entry-6b72376a740f9e"></a>

### `soft_body_get_total_mass(body: RID) → float`

Модификаторы `const`

Возвращает общую массу, присвоенную данному мягкому телу.

<a id="entry-c33fee9d614172"></a>

### `soft_body_is_point_pinned(body: RID, point_index: int) → bool`

Модификаторы `const`

Возвращает, закреплённую ли заданную точку мягкого тела.

<a id="entry-772de6d3307669"></a>

### `soft_body_move_point(body: RID, point_index: int, global_position: Vector3) → void`

Перемещает заданную точку мягкого тела в положение в глобальных координатах.

<a id="entry-e7ceb1e5486438"></a>

### `soft_body_pin_point(body: RID, point_index: int, pin: bool) → void`

Прикрепляет или открепляет заданную точку мягкого тела на основе значения `pin`.
**Примечание:** Прикрепление точки фактически делает ее кинематической, предотвращая воздействие на нее сил, но вы все равно можете перемещать ее с помощью `soft_body_move_point`.

<a id="entry-d24c36c10cadca"></a>

### `soft_body_remove_all_pinned_points(body: RID) → void`

Открепляет все точки заданного мягкого тела.

<a id="entry-3636f5e8dbbfec"></a>

### `soft_body_remove_collision_exception(body: RID, body_b: RID) → void`

Удаляет указанное тело из списка тел, освобожденных от столкновений.

<a id="entry-26550323c67324"></a>

### `soft_body_set_collision_layer(body: RID, layer: int) → void`

Устанавливает физический слой или слои, к которым принадлежит заданное мягкое тело.

<a id="entry-36494f472dc8a0"></a>

### `soft_body_set_collision_mask(body: RID, mask: int) → void`

Устанавливает физический слой или слои, с которыми может сталкиваться заданное мягкое тело.

<a id="entry-e463240fee95e5"></a>

### `soft_body_set_damping_coefficient(body: RID, damping_coefficient: float) → void`

Устанавливает коэффициент затухания данного мягкого тела. Более высокие значения будут замедлять тело более заметно при приложении сил.

<a id="entry-eaab8e55882034"></a>

### `soft_body_set_drag_coefficient(body: RID, drag_coefficient: float) → void`

Устанавливает коэффициент сопротивления данного мягкого тела. Более высокие значения увеличивают сопротивление воздуха этого тела.
**Примечание:** Это значение в настоящее время не используется в стандартной реализации физики Godot.

<a id="entry-a795a8bd6d576b"></a>

### `soft_body_set_linear_stiffness(body: RID, stiffness: float) → void`

Устанавливает линейную жесткость заданного мягкого тела. Более высокие значения приведут к более жесткому телу, а более низкие значения увеличат способность тела изгибаться. Значение может быть между `0.0` и `1.0` (включительно).

<a id="entry-bed25c0982180e"></a>

### `soft_body_set_mesh(body: RID, mesh: RID) → void`

Устанавливает сетку заданного мягкого тела.

<a id="entry-436b10c774e486"></a>

### `soft_body_set_pressure_coefficient(body: RID, pressure_coefficient: float) → void`

Устанавливает коэффициент давления данного мягкого тела. Имитирует нарастание давления изнутри этого тела. Более высокие значения увеличивают силу этого эффекта.

<a id="entry-49f1ef7faebe9c"></a>

### `soft_body_set_ray_pickable(body: RID, enable: bool) → void`

Устанавливает, будет ли заданное мягкое тело доступно для выбора при использовании выбора объекта.

<a id="entry-b9d6cbc6b4ce84"></a>

### `soft_body_set_shrinking_factor(body: RID, shrinking_factor: float) → void`

Устанавливает коэффициент сжатия заданного мягкого тела.

<a id="entry-5246700418c447"></a>

### `soft_body_set_simulation_precision(body: RID, simulation_precision: int) → void`

Устанавливает точность моделирования данного мягкого тела. Увеличение этого значения улучшит результирующее моделирование, но может повлиять на производительность. Используйте с осторожностью.

<a id="entry-9b4c4c6c09365b"></a>

### `soft_body_set_space(body: RID, space: RID) → void`

Назначает пространство данному мягкому телу (см. `space_create`).

<a id="entry-5ebecd733c279a"></a>

### `soft_body_set_state(body: RID, state: int, variant: Variant) → void`

Аргумент `state` · Перечисление `PhysicsServer3D.BodyState`

Устанавливает заданное состояние тела для заданного тела.
**Примечание:** Реализация физики Godot по умолчанию не поддерживает `BODY_STATE_LINEAR_VELOCITY`, `BODY_STATE_ANGULAR_VELOCITY`, `BODY_STATE_SLEEPING` или `BODY_STATE_CAN_SLEEP`.

<a id="entry-a1383ad316d80b"></a>

### `soft_body_set_total_mass(body: RID, total_mass: float) → void`

Устанавливает общую массу для данного мягкого тела.

<a id="entry-c2ea0a2575eb3e"></a>

### `soft_body_set_transform(body: RID, transform: Transform3D) → void`

Устанавливает глобальное преобразование заданного мягкого тела.

<a id="entry-173ce1c831522c"></a>

### `soft_body_update_rendering_server(body: RID, rendering_server_handler: PhysicsServer3DRenderingServerHandler) → void`

Запрашивает, чтобы физический сервер обновлял сервер рендеринга последними позициями точек заданного мягкого тела через интерфейс `rendering_server_handler`.

<a id="entry-5f3649ba77f526"></a>

### `space_create() → RID`

Создает пространство. Пространство — это набор параметров для физического движка, которые можно назначить области или телу. Его можно назначить области с помощью `area_set_space` или телу с помощью `body_set_space`.

<a id="entry-07926bdca1c234"></a>

### `space_get_direct_state(space: RID) → PhysicsDirectSpaceState3D`

Возвращает состояние пространства, [PhysicsDirectSpaceState3D](type-PhysicsDirectSpaceState3D.md). Этот объект можно использовать для создания запросов на столкновение/пересечение.

<a id="entry-ab556653c47b65"></a>

### `space_get_param(space: RID, param: int) → float`

Модификаторы `const`

Аргумент `param` · Перечисление `PhysicsServer3D.SpaceParameter`

Возвращает значение параметра пространства.

<a id="entry-a1976f1ccc94a5"></a>

### `space_is_active(space: RID) → bool`

Модификаторы `const`

Возвращает, активно ли пространство.

<a id="entry-98bceea457e037"></a>

### `space_set_active(space: RID, active: bool) → void`

Отмечает пространство как активное. Не будет иметь эффекта, если не назначено области или телу.

<a id="entry-f724a1a3f47780"></a>

### `space_set_param(space: RID, param: int, value: float) → void`

Аргумент `param` · Перечисление `PhysicsServer3D.SpaceParameter`

Устанавливает значение для параметра пространства. Список доступных параметров находится в константах `SpaceParameter`.

<a id="entry-1c944b4a5006bb"></a>

### `sphere_shape_create() → RID`

Создает 3D сферическую форму на физическом сервере и возвращает [RID](type-RID.md), идентифицирующий ее. Используйте `shape_set_data` для установки радиуса сферы.

<a id="entry-a011883d8a681f"></a>

### `world_boundary_shape_create() → RID`

Создает 3D форму границы мира на физическом сервере и возвращает [RID](type-RID.md), идентифицирующий ее. Используйте `shape_set_data` для установки свойств направления нормали и расстояния формы.

## Константы и перечисления

<a id="entry-4637066ccfd2c2"></a>

### `JOINT_TYPE_PIN`

Значение `0` · Перечисление `JointType`

[Joint3D](type-Joint3D.md) — это [PinJoint3D](type-PinJoint3D.md).

<a id="entry-789c5344be7c0c"></a>

### `JOINT_TYPE_HINGE`

Значение `1` · Перечисление `JointType`

[Joint3D](type-Joint3D.md) — это [HingeJoint3D](type-HingeJoint3D.md).

<a id="entry-a5e3a2b4595d5c"></a>

### `JOINT_TYPE_SLIDER`

Значение `2` · Перечисление `JointType`

[Joint3D](type-Joint3D.md) — это [SliderJoint3D](type-SliderJoint3D.md).

<a id="entry-c0171103165a6b"></a>

### `JOINT_TYPE_CONE_TWIST`

Значение `3` · Перечисление `JointType`

[Joint3D](type-Joint3D.md) — это [ConeTwistJoint3D](type-ConeTwistJoint3D.md).

<a id="entry-dc0b1b7aaa33e5"></a>

### `JOINT_TYPE_6DOF`

Значение `4` · Перечисление `JointType`

[Joint3D](type-Joint3D.md) — это [Generic6DOFJoint3D](type-Generic6DOFJoint3D.md).

<a id="entry-e297d6ff3f4b48"></a>

### `JOINT_TYPE_MAX`

Значение `5` · Перечисление `JointType`

Представляет размер перечисления `JointType`.

<a id="entry-58d7e653f8885f"></a>

### `PIN_JOINT_BIAS`

Значение `0` · Перечисление `PinJointParam`

Сила, с которой закрепленные объекты пытаются оставаться в позиционном отношении друг к другу. Чем выше значение, тем сильнее сила.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-2890e68737359f"></a>

### `PIN_JOINT_DAMPING`

Значение `1` · Перечисление `PinJointParam`

Сила, с которой закрепленные объекты пытаются сохранить свою скорость относительно друг друга. Чем выше значение, тем сильнее сила.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-99c90c49a90cd0"></a>

### `PIN_JOINT_IMPULSE_CLAMP`

Значение `2` · Перечисление `PinJointParam`

Если значение больше 0, это максимальное значение импульса, который Joint3D прикладывает к своим концам.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-ae6554a33030f4"></a>

### `HINGE_JOINT_BIAS`

Значение `0` · Перечисление `HingeJointParam`

Скорость, с которой два тела притягиваются друг к другу при движении в разных направлениях.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-08366789cea15e"></a>

### `HINGE_JOINT_LIMIT_UPPER`

Значение `1` · Перечисление `HingeJointParam`

Максимальный угол поворота Шарнира.

<a id="entry-9026330519d0b2"></a>

### `HINGE_JOINT_LIMIT_LOWER`

Значение `2` · Перечисление `HingeJointParam`

Минимальное вращение вокруг Шарнира.

<a id="entry-b9db1495810373"></a>

### `HINGE_JOINT_LIMIT_BIAS`

Значение `3` · Перечисление `HingeJointParam`

Скорость, с которой корректируется вращение вокруг оси, перпендикулярной шарниру.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-cb5bee0a053c04"></a>

### `HINGE_JOINT_LIMIT_SOFTNESS`

Значение `4` · Перечисление `HingeJointParam`

**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-b31cd09e741009"></a>

### `HINGE_JOINT_LIMIT_RELAXATION`

Значение `5` · Перечисление `HingeJointParam`

Чем ниже это значение, тем сильнее замедляется вращение.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-d8d55890dd5583"></a>

### `HINGE_JOINT_MOTOR_TARGET_VELOCITY`

Значение `6` · Перечисление `HingeJointParam`

Целевая скорость двигателя.

<a id="entry-74c56bc617fe40"></a>

### `HINGE_JOINT_MOTOR_MAX_IMPULSE`

Значение `7` · Перечисление `HingeJointParam`

Максимальное ускорение двигателя.

<a id="entry-bdfc36ab971502"></a>

### `HINGE_JOINT_FLAG_USE_LIMIT`

Значение `0` · Перечисление `HingeJointFlag`

Если `true`, шарнир имеет максимальное и минимальное вращение.

<a id="entry-c95aa5d5129366"></a>

### `HINGE_JOINT_FLAG_ENABLE_MOTOR`

Значение `1` · Перечисление `HingeJointFlag`

Если `true`, двигатель вращает шарнир.

<a id="entry-d49fe894688037"></a>

### `SLIDER_JOINT_LINEAR_LIMIT_UPPER`

Значение `0` · Перечисление `SliderJointParam`

Максимальная разница между точками поворота по оси X до наступления амортизации.

<a id="entry-d3a1e0315dc894"></a>

### `SLIDER_JOINT_LINEAR_LIMIT_LOWER`

Значение `1` · Перечисление `SliderJointParam`

Минимальная разница между точками поворота по оси X до наступления амортизации.

<a id="entry-358b20aa9b351d"></a>

### `SLIDER_JOINT_LINEAR_LIMIT_SOFTNESS`

Значение `2` · Перечисление `SliderJointParam`

Коэффициент, применяемый к перемещению вдоль оси ползунка после превышения предельных значений. Чем ниже значение, тем медленнее движение.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-77e81ec462253d"></a>

### `SLIDER_JOINT_LINEAR_LIMIT_RESTITUTION`

Значение `3` · Перечисление `SliderJointParam`

Величина восстановления после превышения пределов. Чем ниже значение, тем больше энергии скорости теряется.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-dc6430ad15d116"></a>

### `SLIDER_JOINT_LINEAR_LIMIT_DAMPING`

Значение `4` · Перечисление `SliderJointParam`

Величина демпфирования после превышения пределов, заданных ползунком.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-657f84d314c5fd"></a>

### `SLIDER_JOINT_LINEAR_MOTION_SOFTNESS`

Значение `5` · Перечисление `SliderJointParam`

Коэффициент, применяемый к перемещению вдоль оси ползунка, пока ползунок находится в пределах допустимых значений. Чем меньше значение, тем медленнее перемещение.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-808dc4dc0d92a8"></a>

### `SLIDER_JOINT_LINEAR_MOTION_RESTITUTION`

Значение `6` · Перечисление `SliderJointParam`

Величина восстановления в пределах диапазона ползунка.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-f73c5ad222b74f"></a>

### `SLIDER_JOINT_LINEAR_MOTION_DAMPING`

Значение `7` · Перечисление `SliderJointParam`

Величина демпфирования в пределах диапазона ползунка.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-f216db5f1eb68b"></a>

### `SLIDER_JOINT_LINEAR_ORTHOGONAL_SOFTNESS`

Значение `8` · Перечисление `SliderJointParam`

Коэффициент, применяемый к перемещению вдоль осей, перпендикулярных ползунку.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-842167c0818060"></a>

### `SLIDER_JOINT_LINEAR_ORTHOGONAL_RESTITUTION`

Значение `9` · Перечисление `SliderJointParam`

Величина восстановления при движении вдоль осей, перпендикулярных ползунку.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-92e0e602104eba"></a>

### `SLIDER_JOINT_LINEAR_ORTHOGONAL_DAMPING`

Значение `10` · Перечисление `SliderJointParam`

Величина демпфирования при движении вдоль осей, перпендикулярных ползунку.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-7ac51b45fda16d"></a>

### `SLIDER_JOINT_ANGULAR_LIMIT_UPPER`

Значение `11` · Перечисление `SliderJointParam`

Верхний предел вращения ползунка.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-ffdf31f0844d14"></a>

### `SLIDER_JOINT_ANGULAR_LIMIT_LOWER`

Значение `12` · Перечисление `SliderJointParam`

Нижний предел вращения ползунка.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-3bf7a532014eb6"></a>

### `SLIDER_JOINT_ANGULAR_LIMIT_SOFTNESS`

Значение `13` · Перечисление `SliderJointParam`

Коэффициент, применяемый ко всем вращениям после превышения предела.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-e937873b1af0fc"></a>

### `SLIDER_JOINT_ANGULAR_LIMIT_RESTITUTION`

Значение `14` · Перечисление `SliderJointParam`

Величина восстановления вращения при превышении предела.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-8be11013f315c5"></a>

### `SLIDER_JOINT_ANGULAR_LIMIT_DAMPING`

Значение `15` · Перечисление `SliderJointParam`

Величина затухания вращения при превышении предела.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-a460418dd4c1d5"></a>

### `SLIDER_JOINT_ANGULAR_MOTION_SOFTNESS`

Значение `16` · Перечисление `SliderJointParam`

Коэффициент, применяемый ко всем вращениям в пределах допустимых значений.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-1ace3c1af797bf"></a>

### `SLIDER_JOINT_ANGULAR_MOTION_RESTITUTION`

Значение `17` · Перечисление `SliderJointParam`

Величина восстановления вращения в пределах допустимых значений.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-a9c19e082ec50a"></a>

### `SLIDER_JOINT_ANGULAR_MOTION_DAMPING`

Значение `18` · Перечисление `SliderJointParam`

Величина затухания вращения в пределах допустимых значений.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-93fd8ed7d47544"></a>

### `SLIDER_JOINT_ANGULAR_ORTHOGONAL_SOFTNESS`

Значение `19` · Перечисление `SliderJointParam`

Коэффициент, применяемый ко всем вращениям относительно осей, ортогональных ползунку.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-5929f737fea09e"></a>

### `SLIDER_JOINT_ANGULAR_ORTHOGONAL_RESTITUTION`

Значение `20` · Перечисление `SliderJointParam`

Величина восстановления вращения относительно осей, ортогональных ползунку.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-0558bbdb0f5b40"></a>

### `SLIDER_JOINT_ANGULAR_ORTHOGONAL_DAMPING`

Значение `21` · Перечисление `SliderJointParam`

Величина демпфирования вращения относительно осей, ортогональных ползунку.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-1cc637b7c8ef16"></a>

### `SLIDER_JOINT_MAX`

Значение `22` · Перечисление `SliderJointParam`

Представляет размер перечисления `SliderJointParam`.

<a id="entry-dee8e1a470b4af"></a>

### `CONE_TWIST_JOINT_SWING_SPAN`

Значение `0` · Перечисление `ConeTwistJointParam`

Поворот — это вращение из стороны в сторону вокруг оси, перпендикулярной оси скручивания.
Размах поворота определяет, какая часть вращения не будет скорректирована вдоль оси поворота.
Может быть определен как люфт в [ConeTwistJoint3D](type-ConeTwistJoint3D.md). Если он меньше 0,05, это поведение блокируется.

<a id="entry-b0a50aaf4c6bbc"></a>

### `CONE_TWIST_JOINT_TWIST_SPAN`

Значение `1` · Перечисление `ConeTwistJointParam`

Скручивание — это вращение вокруг оси скручивания; это значение определяет, насколько сильно может скручиваться сустав. Скручивание блокируется, если оно меньше 0,05.

<a id="entry-f07d792c7668b1"></a>

### `CONE_TWIST_JOINT_BIAS`

Значение `2` · Перечисление `ConeTwistJointParam`

Скорость, с которой будет происходить раскачивание или поворот. Чем выше значение, тем быстрее.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-e89ef77a331360"></a>

### `CONE_TWIST_JOINT_SOFTNESS`

Значение `3` · Перечисление `ConeTwistJointParam`

Если значение параметра Joint3D слишком низкое, для поворота сустава потребуется больше усилий.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-9d0e917f484315"></a>

### `CONE_TWIST_JOINT_RELAXATION`

Значение `4` · Перечисление `ConeTwistJointParam`

Определяет скорость синхронизации разницы скоростей качания и вращения с обеих сторон.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-8a14ff5ad2bffb"></a>

### `G6DOF_JOINT_LINEAR_LOWER_LIMIT`

Значение `0` · Перечисление `G6DOFJointAxisParam`

Минимальная разница между осями точек поворота.

<a id="entry-a939e06aa49347"></a>

### `G6DOF_JOINT_LINEAR_UPPER_LIMIT`

Значение `1` · Перечисление `G6DOFJointAxisParam`

Максимальная разница между осями точек поворота.

<a id="entry-8fb5cb459cb9cb"></a>

### `G6DOF_JOINT_LINEAR_LIMIT_SOFTNESS`

Значение `2` · Перечисление `G6DOFJointAxisParam`

Коэффициент, применяемый к движению по осям. Чем ниже значение, тем медленнее движение.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-e9ffb2fb56bf2c"></a>

### `G6DOF_JOINT_LINEAR_RESTITUTION`

Значение `3` · Перечисление `G6DOFJointAxisParam`

Величина восстановления при движении по осям. Чем ниже значение, тем больше энергии скорости теряется.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-d9cfc8bf7aa877"></a>

### `G6DOF_JOINT_LINEAR_DAMPING`

Значение `4` · Перечисление `G6DOFJointAxisParam`

Величина затухания, происходящего при линейном перемещении вдоль осей.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-a581cfd72424a0"></a>

### `G6DOF_JOINT_LINEAR_MOTOR_TARGET_VELOCITY`

Значение `5` · Перечисление `G6DOFJointAxisParam`

Скорость, которую будет пытаться достичь линейный двигатель сочленения.

<a id="entry-bfd08040115596"></a>

### `G6DOF_JOINT_LINEAR_MOTOR_FORCE_LIMIT`

Значение `6` · Перечисление `G6DOFJointAxisParam`

Максимальная сила, которую может приложить линейный двигатель, пытаясь достичь целевой скорости.

<a id="entry-71d8dd96e897e8"></a>

### `G6DOF_JOINT_LINEAR_SPRING_STIFFNESS`

Значение `7` · Перечисление `G6DOFJointAxisParam`

Выбирает коэффициент жёсткости линейной пружины соединения.

<a id="entry-9e5c623462496b"></a>

### `G6DOF_JOINT_LINEAR_SPRING_DAMPING`

Значение `8` · Перечисление `G6DOFJointAxisParam`

Выбирает коэффициент затухания линейной пружины соединения.

<a id="entry-482a1e34cf4600"></a>

### `G6DOF_JOINT_LINEAR_SPRING_EQUILIBRIUM_POINT`

Значение `9` · Перечисление `G6DOFJointAxisParam`

Выбирает положение равновесия линейной пружины соединения.

<a id="entry-f8c1a0066c5164"></a>

### `G6DOF_JOINT_ANGULAR_LOWER_LIMIT`

Значение `10` · Перечисление `G6DOFJointAxisParam`

Минимальное вращение в отрицательном направлении для освобождения и вращения вокруг осей.

<a id="entry-da3d9218925908"></a>

### `G6DOF_JOINT_ANGULAR_UPPER_LIMIT`

Значение `11` · Перечисление `G6DOFJointAxisParam`

Минимальное вращение в положительном направлении для освобождения и вращения вокруг осей.

<a id="entry-1b4a871c64b5c7"></a>

### `G6DOF_JOINT_ANGULAR_LIMIT_SOFTNESS`

Значение `12` · Перечисление `G6DOFJointAxisParam`

Множитель, который умножается на все повороты относительно осей.
**Примечание:** Поддерживается только при использовании Godot Physics 3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-437cc311ee22c9"></a>

### `G6DOF_JOINT_ANGULAR_DAMPING`

Значение `13` · Перечисление `G6DOFJointAxisParam`

Величина вращательного демпфирования относительно осей. Чем ниже значение, тем сильнее демпфирование.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-86b7d73fbb8b9d"></a>

### `G6DOF_JOINT_ANGULAR_RESTITUTION`

Значение `14` · Перечисление `G6DOFJointAxisParam`

Величина восстановления вращения относительно осей. Чем ниже значение, тем больше восстановление.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-5c3c9c161c9a1b"></a>

### `G6DOF_JOINT_ANGULAR_FORCE_LIMIT`

Значение `15` · Перечисление `G6DOFJointAxisParam`

Максимальная сила, которая может возникнуть при вращении вокруг осей.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-3e835bd5269a4a"></a>

### `G6DOF_JOINT_ANGULAR_ERP`

Значение `16` · Перечисление `G6DOFJointAxisParam`

При коррекции пересечения пределов вращения относительно осей этот коэффициент допустимой погрешности определяет, насколько замедляется коррекция. Чем ниже значение, тем медленнее.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-cda31914940905"></a>

### `G6DOF_JOINT_ANGULAR_MOTOR_TARGET_VELOCITY`

Значение `17` · Перечисление `G6DOFJointAxisParam`

Целевая скорость двигателя по осям.

<a id="entry-f22acd9d273250"></a>

### `G6DOF_JOINT_ANGULAR_MOTOR_FORCE_LIMIT`

Значение `18` · Перечисление `G6DOFJointAxisParam`

Максимальное ускорение двигателя по осям.

<a id="entry-225d841b6d133d"></a>

### `G6DOF_JOINT_ANGULAR_SPRING_STIFFNESS`

Значение `19` · Перечисление `G6DOFJointAxisParam`

Выбирает коэффициент жёсткости угловой пружины соединения.

<a id="entry-28f2c3a212837a"></a>

### `G6DOF_JOINT_ANGULAR_SPRING_DAMPING`

Значение `20` · Перечисление `G6DOFJointAxisParam`

Выбирает коэффициент затухания угловой пружины соединения.

<a id="entry-5a2cd3d6f86e50"></a>

### `G6DOF_JOINT_ANGULAR_SPRING_EQUILIBRIUM_POINT`

Значение `21` · Перечисление `G6DOFJointAxisParam`

Выбирает положение равновесия угловой пружины соединения.

<a id="entry-23f726bfd4e680"></a>

### `G6DOF_JOINT_MAX`

Значение `22` · Перечисление `G6DOFJointAxisParam`

Представляет размер перечисления `G6DOFJointAxisParam`.

<a id="entry-ff222866c3a97e"></a>

### `G6DOF_JOINT_FLAG_ENABLE_LINEAR_LIMIT`

Значение `0` · Перечисление `G6DOFJointAxisFlag`

Если установлено, то линейное движение возможно в заданных пределах.

<a id="entry-2967cc61194238"></a>

### `G6DOF_JOINT_FLAG_ENABLE_ANGULAR_LIMIT`

Значение `1` · Перечисление `G6DOFJointAxisFlag`

Если установлено, возможно вращательное движение.

<a id="entry-ddab939d463eed"></a>

### `G6DOF_JOINT_FLAG_ENABLE_ANGULAR_SPRING`

Значение `2` · Перечисление `G6DOFJointAxisFlag`

Управляет включением угловой пружины соединения.

<a id="entry-f585e2b384d593"></a>

### `G6DOF_JOINT_FLAG_ENABLE_LINEAR_SPRING`

Значение `3` · Перечисление `G6DOFJointAxisFlag`

Управляет включением линейной пружины соединения.

<a id="entry-76dc0ca655e7c2"></a>

### `G6DOF_JOINT_FLAG_ENABLE_MOTOR`

Значение `4` · Перечисление `G6DOFJointAxisFlag`

Если установлено, по этим осям имеется вращательный двигатель.

<a id="entry-88c4f28166c79a"></a>

### `G6DOF_JOINT_FLAG_ENABLE_LINEAR_MOTOR`

Значение `5` · Перечисление `G6DOFJointAxisFlag`

Если установлено, на этой оси имеется линейный двигатель, который нацеливается на определенную скорость.

<a id="entry-dc068e72d90cd4"></a>

### `G6DOF_JOINT_FLAG_MAX`

Значение `6` · Перечисление `G6DOFJointAxisFlag`

Представляет размер перечисления `G6DOFJointAxisFlag`.

<a id="entry-0e40edf340e8f1"></a>

### `SHAPE_WORLD_BOUNDARY`

Значение `0` · Перечисление `ShapeType`

Константа для создания формы границы мира (используется ресурсом [WorldBoundaryShape3D](type-WorldBoundaryShape3D.md)).

<a id="entry-a761dbf6f49743"></a>

### `SHAPE_SEPARATION_RAY`

Значение `1` · Перечисление `ShapeType`

Константа для создания формы разделительного луча (используется ресурсом [SeparationRayShape3D](type-SeparationRayShape3D.md)).

<a id="entry-e748b256db18d0"></a>

### `SHAPE_SPHERE`

Значение `2` · Перечисление `ShapeType`

Константа для создания сферической формы (используется ресурсом [SphereShape3D](type-SphereShape3D.md)).

<a id="entry-873448835a2b94"></a>

### `SHAPE_BOX`

Значение `3` · Перечисление `ShapeType`

Константа для создания прямоугольной формы (используется ресурсом [BoxShape3D](type-BoxShape3D.md)).

<a id="entry-e618b6d6882354"></a>

### `SHAPE_CAPSULE`

Значение `4` · Перечисление `ShapeType`

Константа для создания формы капсулы (используется ресурсом [CapsuleShape3D](type-CapsuleShape3D.md)).

<a id="entry-2fd7b9338b8a3d"></a>

### `SHAPE_CYLINDER`

Значение `5` · Перечисление `ShapeType`

Константа для создания цилиндрической формы (используется ресурсом [CylinderShape3D](type-CylinderShape3D.md)).

<a id="entry-84c67c381d11b3"></a>

### `SHAPE_CONVEX_POLYGON`

Значение `6` · Перечисление `ShapeType`

Константа для создания выпуклой многоугольной фигуры (используется ресурсом [ConvexPolygonShape3D](type-ConvexPolygonShape3D.md)).

<a id="entry-0d1fc5862f0314"></a>

### `SHAPE_CONCAVE_POLYGON`

Значение `7` · Перечисление `ShapeType`

Константа для создания вогнутой многоугольной (тримеш) формы (используется ресурсом [ConcavePolygonShape3D](type-ConcavePolygonShape3D.md)).

<a id="entry-65b04278e4364a"></a>

### `SHAPE_HEIGHTMAP`

Значение `8` · Перечисление `ShapeType`

Константа для создания формы карты высот (используется ресурсом [HeightMapShape3D](type-HeightMapShape3D.md)).

<a id="entry-7861195ed5c59c"></a>

### `SHAPE_SOFT_BODY`

Значение `9` · Перечисление `ShapeType`

Константа, используемая внутри для создания мягкой формы тела. Любая попытка создать подобную форму приводит к ошибке.

<a id="entry-07fec8f8028494"></a>

### `SHAPE_CUSTOM`

Значение `10` · Перечисление `ShapeType`

Константа, используемая внутри для создания пользовательской формы. Любая попытка создать подобную форму приводит к ошибке при использовании Godot Physics или Jolt Physics.

<a id="entry-b215e126f323d6"></a>

### `AREA_PARAM_GRAVITY_OVERRIDE_MODE`

Значение `0` · Перечисление `AreaParameter`

Константа для установки/получения режима переопределения гравитации в области. См. `AreaSpaceOverrideMode` для возможных значений.

<a id="entry-a47dc8100fb4bc"></a>

### `AREA_PARAM_GRAVITY`

Значение `1` · Перечисление `AreaParameter`

Константа для установки/получения силы гравитации в определенной области.

<a id="entry-b65d2abdf088d3"></a>

### `AREA_PARAM_GRAVITY_VECTOR`

Значение `2` · Перечисление `AreaParameter`

Константа для установки/получения вектора/центра гравитации в области.

<a id="entry-dac1e501aa8830"></a>

### `AREA_PARAM_GRAVITY_IS_POINT`

Значение `3` · Перечисление `AreaParameter`

Константа для установки/получения информации о том, является ли вектор силы тяжести области направлением или центральной точкой.

<a id="entry-b8408818c5fc71"></a>

### `AREA_PARAM_GRAVITY_POINT_UNIT_DISTANCE`

Значение `4` · Перечисление `AreaParameter`

Константа для установки/получения расстояния, на котором сила гравитации равна силе гравитации, контролируемой `AREA_PARAM_GRAVITY`. Например, на планете радиусом 100 метров с поверхностной гравитацией 4,0 м/с² установите гравитацию на 4,0, а единичное расстояние на 100,0. Гравитация будет спадать в соответствии с законом обратных квадратов, поэтому в этом примере на расстоянии 200 метров от центра гравитация будет составлять 1,0 м/с² (в два раза больше расстояния, 1/4 гравитации), на расстоянии 50 метров она будет составлять 16,0 м/с² (в два раза больше расстояния, 4x гравитации) и т. д.
Вышесказанное верно только в том случае, если единичное расстояние является положительным числом. Если установлено значение 0,0, гравитация будет постоянной независимо от расстояния.

<a id="entry-6c107260dd4852"></a>

### `AREA_PARAM_LINEAR_DAMP_OVERRIDE_MODE`

Значение `5` · Перечисление `AreaParameter`

Константа для установки/получения режима переопределения линейного затухания в области. См. `AreaSpaceOverrideMode` для возможных значений.

<a id="entry-7b5ef29be8404d"></a>

### `AREA_PARAM_LINEAR_DAMP`

Значение `6` · Перечисление `AreaParameter`

Константа для установки/получения линейного коэффициента затухания области.

<a id="entry-0c65f12cedfe90"></a>

### `AREA_PARAM_ANGULAR_DAMP_OVERRIDE_MODE`

Значение `7` · Перечисление `AreaParameter`

Константа для установки/получения режима переопределения углового демпфирования в области. См. `AreaSpaceOverrideMode` для возможных значений.

<a id="entry-e683fb849f5e23"></a>

### `AREA_PARAM_ANGULAR_DAMP`

Значение `8` · Перечисление `AreaParameter`

Константа для установки/получения углового коэффициента затухания области.

<a id="entry-17d6cca1d21bf0"></a>

### `AREA_PARAM_PRIORITY`

Значение `9` · Перечисление `AreaParameter`

Константа для установки/получения приоритета (порядка обработки) области.

<a id="entry-785fa04b0af47a"></a>

### `AREA_PARAM_WIND_FORCE_MAGNITUDE`

Значение `10` · Перечисление `AreaParameter`

Константа для установки/получения величины силы ветра, специфичной для области. Эта сила ветра применяется только к узлам [SoftBody3D](type-SoftBody3D.md). Другие физические тела в настоящее время не подвержены влиянию ветра.

<a id="entry-bdea41753ec7c3"></a>

### `AREA_PARAM_WIND_SOURCE`

Значение `11` · Перечисление `AreaParameter`

Константа для установки/получения трехмерного вектора, определяющего начало координат, откуда дует ветер в определенной области.

<a id="entry-6bc6ba33c957db"></a>

### `AREA_PARAM_WIND_DIRECTION`

Значение `12` · Перечисление `AreaParameter`

Константа для установки/получения трехмерного вектора, определяющего направление, в котором дует ветер в определенной местности.

<a id="entry-b9980979c062c9"></a>

### `AREA_PARAM_WIND_ATTENUATION_FACTOR`

Значение `13` · Перечисление `AreaParameter`

Константа для установки/получения экспоненциальной скорости, с которой сила ветра уменьшается с расстоянием от источника.

<a id="entry-3014c71b7f66f8"></a>

### `AREA_SPACE_OVERRIDE_DISABLED`

Значение `0` · Перечисление `AreaSpaceOverrideMode`

Эта область не влияет на гравитацию/влажность. Это, как правило, области, которые существуют только для обнаружения столкновений и объектов, входящих или выходящих из них.

<a id="entry-1daf0b895ce523"></a>

### `AREA_SPACE_OVERRIDE_COMBINE`

Значение `1` · Перечисление `AreaSpaceOverrideMode`

Эта область добавляет свои значения гравитации/влажности к тому, что было рассчитано до сих пор. Таким образом, многие перекрывающиеся области могут объединить свою физику, чтобы создать интересные эффекты.

<a id="entry-fd1cf3c13c1b22"></a>

### `AREA_SPACE_OVERRIDE_COMBINE_REPLACE`

Значение `2` · Перечисление `AreaSpaceOverrideMode`

Эта область добавляет свои значения гравитации/влажности ко всему, что было рассчитано до сих пор. Затем перестает учитывать остальные области, даже область по умолчанию.

<a id="entry-12056e23b3d601"></a>

### `AREA_SPACE_OVERRIDE_REPLACE`

Значение `3` · Перечисление `AreaSpaceOverrideMode`

Эта область заменяет любую гравитацию/влажность, даже заданную по умолчанию, и прекращает учитывать остальные области.

<a id="entry-2fd03fe90f1b05"></a>

### `AREA_SPACE_OVERRIDE_REPLACE_COMBINE`

Значение `4` · Перечисление `AreaSpaceOverrideMode`

Эта область заменяет все рассчитанные до сих пор значения гравитации/влажности, но продолжает рассчитывать остальные области, вплоть до области по умолчанию.

<a id="entry-a12d4dada82b6e"></a>

### `BODY_MODE_STATIC`

Значение `0` · Перечисление `BodyMode`

Константа для статических тел. В этом режиме тело может перемещаться только пользовательским кодом и не сталкивается с другими телами на своем пути при перемещении.

<a id="entry-9c577406595871"></a>

### `BODY_MODE_KINEMATIC`

Значение `1` · Перечисление `BodyMode`

Константа для кинематических тел. В этом режиме тело может перемещаться только пользовательским кодом и сталкиваться с другими телами на своем пути.

<a id="entry-ca37b86e6befb9"></a>

### `BODY_MODE_RIGID`

Значение `2` · Перечисление `BodyMode`

Постоянная для твердых тел. В этом режиме тело может толкаться другими телами и к нему могут быть приложены силы.

<a id="entry-b8f4cc123899ac"></a>

### `BODY_MODE_RIGID_LINEAR`

Значение `3` · Перечисление `BodyMode`

Постоянная для линейных твердых тел. В этом режиме тело не может вращаться, и только его линейная скорость подвержена влиянию внешних сил.

<a id="entry-e3b4bac1fd59ef"></a>

### `BODY_PARAM_BOUNCE`

Значение `0` · Перечисление `BodyParameter`

Константа для установки/получения коэффициента упругости тела.

<a id="entry-ab11873938da93"></a>

### `BODY_PARAM_FRICTION`

Значение `1` · Перечисление `BodyParameter`

Постоянная величина, устанавливающая/получающая трение тела.

<a id="entry-bdbf5815845088"></a>

### `BODY_PARAM_MASS`

Значение `2` · Перечисление `BodyParameter`

Константа для установки/получения массы тела.

<a id="entry-d1e24cb01cdd99"></a>

### `BODY_PARAM_INERTIA`

Значение `3` · Перечисление `BodyParameter`

Константа для задания/получения инерции тела.

<a id="entry-c53c9729857e08"></a>

### `BODY_PARAM_CENTER_OF_MASS`

Значение `4` · Перечисление `BodyParameter`

Константа для установки/получения положения центра масс тела в локальной системе координат тела.

<a id="entry-4952e816ca1820"></a>

### `BODY_PARAM_GRAVITY_SCALE`

Значение `5` · Перечисление `BodyParameter`

Константа для установки/получения множителя силы тяжести тела.

<a id="entry-84d30f08a9f27b"></a>

### `BODY_PARAM_LINEAR_DAMP_MODE`

Значение `6` · Перечисление `BodyParameter`

Константа для установки/получения линейного режима демпфирования тела. См. `BodyDampMode` для возможных значений.

<a id="entry-f711a6862edaaf"></a>

### `BODY_PARAM_ANGULAR_DAMP_MODE`

Значение `7` · Перечисление `BodyParameter`

Константа для установки/получения режима углового демпфирования тела. См. `BodyDampMode` для возможных значений.

<a id="entry-3e467a2b6e996b"></a>

### `BODY_PARAM_LINEAR_DAMP`

Значение `8` · Перечисление `BodyParameter`

Константа для установки/получения линейного коэффициента затухания тела.

<a id="entry-e88fca58a4e671"></a>

### `BODY_PARAM_ANGULAR_DAMP`

Значение `9` · Перечисление `BodyParameter`

Константа для установки/получения коэффициента углового затухания тела.

<a id="entry-7fe86e22ae736d"></a>

### `BODY_PARAM_MAX`

Значение `10` · Перечисление `BodyParameter`

Представляет размер перечисления `BodyParameter`.

<a id="entry-076da59975c3a0"></a>

### `BODY_DAMP_MODE_COMBINE`

Значение `0` · Перечисление `BodyDampMode`

Значение демпфирования тела добавляется к любому значению, заданному в областях, или к значению по умолчанию.

<a id="entry-14ec542055cfb8"></a>

### `BODY_DAMP_MODE_REPLACE`

Значение `1` · Перечисление `BodyDampMode`

Значение демпфирования тела заменяет любое значение, заданное в областях, или значение по умолчанию.

<a id="entry-edcca261110046"></a>

### `BODY_STATE_TRANSFORM`

Значение `0` · Перечисление `BodyState`

Константа для установки/получения текущей матрицы преобразования тела.

<a id="entry-1dfc470f8a1085"></a>

### `BODY_STATE_LINEAR_VELOCITY`

Значение `1` · Перечисление `BodyState`

Константа для установки/получения текущей линейной скорости тела.

<a id="entry-6771ebdabd0496"></a>

### `BODY_STATE_ANGULAR_VELOCITY`

Значение `2` · Перечисление `BodyState`

Константа для установки/получения текущей угловой скорости тела.

<a id="entry-1d542316d84fdb"></a>

### `BODY_STATE_SLEEPING`

Значение `3` · Перечисление `BodyState`

Постоянно, чтобы заснуть/разбудить тело или узнать, спит ли оно.

<a id="entry-4917487968ecd9"></a>

### `BODY_STATE_CAN_SLEEP`

Значение `4` · Перечисление `BodyState`

Константа для установки/получения информации о том, может ли тело спать.

<a id="entry-1aaea2363cdc0f"></a>

### `AREA_BODY_ADDED`

Значение `0` · Перечисление `AreaBodyStatus`

Значение первого параметра и функция обратного вызова области получает, когда объект входит в одну из ее фигур.

<a id="entry-67a4af4af492a5"></a>

### `AREA_BODY_REMOVED`

Значение `1` · Перечисление `AreaBodyStatus`

Значение первого параметра и функция обратного вызова области получает, когда объект выходит из одной из своих фигур.

<a id="entry-13caf027f55705"></a>

### `INFO_ACTIVE_OBJECTS`

Значение `0` · Перечисление `ProcessInfo`

Константа для получения количества объектов, которые не спят.

<a id="entry-3b33ccca41981b"></a>

### `INFO_COLLISION_PAIRS`

Значение `1` · Перечисление `ProcessInfo`

Константа для получения количества возможных столкновений.

<a id="entry-09828920c39f30"></a>

### `INFO_ISLAND_COUNT`

Значение `2` · Перечисление `ProcessInfo`

Константа для получения количества областей пространства, где может произойти столкновение.

<a id="entry-4bcebd0a186cf0"></a>

### `SPACE_PARAM_CONTACT_RECYCLE_RADIUS`

Значение `0` · Перечисление `SpaceParameter`

Константа для установки/получения максимального расстояния, которое должна пройти пара тел, прежде чем их статус столкновения придется пересчитывать.

<a id="entry-d3632501f24ab2"></a>

### `SPACE_PARAM_CONTACT_MAX_SEPARATION`

Значение `1` · Перечисление `SpaceParameter`

Константа для установки/получения максимального расстояния между фигурами, на котором они могут находиться, прежде чем они будут считаться разделенными и контакт будет отменен.

<a id="entry-93c7093245f11a"></a>

### `SPACE_PARAM_CONTACT_MAX_ALLOWED_PENETRATION`

Значение `2` · Перечисление `SpaceParameter`

Константа для установки/получения максимального расстояния, на которое одна фигура может проникнуть в другую, прежде чем это будет считаться столкновением.

<a id="entry-5f707e4c0e9992"></a>

### `SPACE_PARAM_CONTACT_DEFAULT_BIAS`

Значение `3` · Перечисление `SpaceParameter`

Константа для установки/получения смещения решателя по умолчанию для всех физических контактов. Смещение решателя — это фактор, контролирующий, насколько два объекта «отскакивают» после наложения, чтобы избежать их оставления в этом состоянии из-за числовой неточности.

<a id="entry-38c46e076a66c2"></a>

### `SPACE_PARAM_BODY_LINEAR_VELOCITY_SLEEP_THRESHOLD`

Значение `4` · Перечисление `SpaceParameter`

Константа для установки/получения пороговой линейной скорости активности. Тело, помеченное как потенциально неактивное как по линейной, так и по угловой скорости, будет переведено в спящий режим по истечении заданного времени.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-e87eeffec4754a"></a>

### `SPACE_PARAM_BODY_ANGULAR_VELOCITY_SLEEP_THRESHOLD`

Значение `5` · Перечисление `SpaceParameter`

Константа для установки/получения пороговой угловой скорости активности. Тело, помеченное как потенциально неактивное как по линейной, так и по угловой скорости, будет переведено в спящий режим по истечении заданного времени.
**Примечание:** Поддерживается только при использовании GodotPhysics3D. Этот параметр игнорируется при использовании Jolt Physics.

<a id="entry-36effbb5d8059f"></a>

### `SPACE_PARAM_BODY_TIME_TO_SLEEP`

Значение `6` · Перечисление `SpaceParameter`

Константа для установки/получения максимального времени активности. Тело, отмеченное как потенциально неактивное как для линейной, так и для угловой скорости, будет переведено в спящий режим по истечении этого времени.

<a id="entry-31ec8fcdcfba56"></a>

### `SPACE_PARAM_SOLVER_ITERATIONS`

Значение `7` · Перечисление `SpaceParameter`

Константа для установки/получения количества итераций решателя для контактов и ограничений. Чем больше количество итераций, тем точнее будут столкновения и ограничения. Однако большее количество итераций требует большей мощности ЦП, что может снизить производительность.

<a id="entry-63fc8f3a85e0ff"></a>

### `BODY_AXIS_LINEAR_X`

Значение `1` · Перечисление `BodyAxis`

Выбирает поступательное движение физического тела по оси X.

<a id="entry-fe3e45ba219b15"></a>

### `BODY_AXIS_LINEAR_Y`

Значение `2` · Перечисление `BodyAxis`

Выбирает поступательное движение физического тела по оси Y.

<a id="entry-3b1e983a531e19"></a>

### `BODY_AXIS_LINEAR_Z`

Значение `4` · Перечисление `BodyAxis`

Выбирает поступательное движение физического тела по оси Z.

<a id="entry-8a425dc742fc1c"></a>

### `BODY_AXIS_ANGULAR_X`

Значение `8` · Перечисление `BodyAxis`

Выбирает вращение физического тела по оси X.

<a id="entry-6ce207b83eee29"></a>

### `BODY_AXIS_ANGULAR_Y`

Значение `16` · Перечисление `BodyAxis`

Выбирает вращение физического тела по оси Y.

<a id="entry-a2fce106859f42"></a>

### `BODY_AXIS_ANGULAR_Z`

Значение `32` · Перечисление `BodyAxis`

Выбирает вращение физического тела по оси Z.

## Реализация в исходниках

- [servers/physics_3d/physics_server_3d.cpp](../source/servers/6bde356ac604ae.html)
- [servers/physics_3d/physics_server_3d.h](../source/servers/3e0ae4d64e9eac.html)
