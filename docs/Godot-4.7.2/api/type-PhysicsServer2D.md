# PhysicsServer2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsServer2D.xml)

Серверный интерфейс для низкоуровневого доступа к 2D-физике.

PhysicsServer2D — сервер, отвечающий за всю 2D-физику. Он может напрямую создавать и управлять всеми физическими объектами:
- *пространство* — это самодостаточный мир для физического моделирования. Оно содержит тела, области и сочленения. Его состояние может быть запрошено для получения информации о столкновениях и пересечениях, и можно изменить несколько параметров моделирования.
- *форма* — это геометрическая форма, такая как круг, прямоугольник, капсула или многоугольник. Ее можно использовать для обнаружения столкновений, добавив ее к телу/области, возможно, с дополнительным преобразованием относительно начала координат тела/области. Тела/области могут иметь несколько (преобразованных) форм, добавленных к ним, и одна форма может быть добавлена к телам/областям несколько раз с различными локальными преобразованиями.
- *тело* — это физический объект, который может находиться в статическом, кинематическом или жестком режиме. Его состояние (такое как положение и скорость) можно запрашивать и обновлять. Обратный вызов интеграции силы может быть установлен для настройки физики тела.
- *область* - это область в пространстве, которая может использоваться для обнаружения тел и областей, входящих и выходящих из нее. Обратный вызов мониторинга тела может быть установлен для сообщения о входе/выходе форм тела, и аналогичным образом может быть установлен обратный вызов мониторинга области. Гравитация и демпфирование могут быть переопределены в области путем установки параметров области.
- *соединение* - это ограничение, либо между двумя телами, либо на одном теле относительно точки. Такие параметры, как смещение сочленения и остаточная длина пружинного соединения, могут быть скорректированы.
Физические объекты в [PhysicsServer2D](type-PhysicsServer2D.md) могут быть созданы и изменены независимо; они не должны быть привязаны к узлам в дереве сцены.
**Примечание:** Все узлы 2D-физики используют физический сервер внутренне. Добавление физического узла в дерево сцены приведет к созданию соответствующего физического объекта на физическом сервере. Узел твердого тела регистрирует обратный вызов, который обновляет преобразование узла с преобразованием соответствующего объекта тела на физическом сервере (каждое обновление физики). Узел области регистрирует обратный вызов, чтобы информировать узел области о перекрытиях с соответствующим объектом области на физическом сервере. Узел raycast запрашивает прямое состояние соответствующего пространства на физическом сервере.

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-5942629706bd32"></a>

### `area_add_shape(area: RID, shape: RID, transform: Transform2D = Transform2D(1, 0, 0, 1, 0, 0), disabled: bool = false) → void`

Добавляет фигуру к области с заданным локальным преобразованием. Фигура (вместе со своими свойствами `transform` и `disabled`) добавляется в массив фигур, а фигуры области обычно ссылаются по их индексу в этом массиве.

<a id="entry-fada7e8de990ae"></a>

### `area_attach_canvas_instance_id(area: RID, id: int) → void`

Прикрепляет `ObjectID` холста к области. Используйте `Object.get_instance_id`, чтобы получить `ObjectID` для [CanvasLayer](type-CanvasLayer.md).

<a id="entry-69174d56f82574"></a>

### `area_attach_object_instance_id(area: RID, id: int) → void`

Прикрепляет `ObjectID` [Object](type-Object.md) к области. Используйте `Object.get_instance_id`, чтобы получить `ObjectID` для [CollisionObject2D](type-CollisionObject2D.md).

<a id="entry-8adc0515dc92fe"></a>

### `area_clear_shapes(area: RID) → void`

Удаляет все фигуры из области. Это не удаляет сами фигуры, поэтому их можно продолжать использовать в другом месте или добавлять обратно позже.

<a id="entry-e0c60abf460cb1"></a>

### `area_create() → RID`

Создает объект 2D-области на физическом сервере и возвращает [RID](type-RID.md), который его идентифицирует. Настройки по умолчанию для созданной области включают слой столкновений и маску, установленные на `1`, и `monitorable`, установленные на `false`.
Используйте `area_add_shape`, чтобы добавить к нему формы, используйте `area_set_transform`, чтобы задать его преобразование, и используйте `area_set_space`, чтобы добавить область в пространство. Если вы хотите, чтобы область была обнаруживаемой, используйте `area_set_monitorable`.

<a id="entry-698b2f60955dab"></a>

### `area_get_canvas_instance_id(area: RID) → int`

Модификаторы `const`

Возвращает `ObjectID` холста, прикрепленного к области. Используйте `@GlobalScope.instance_from_id`, чтобы получить [CanvasLayer](type-CanvasLayer.md) из ненулевого `ObjectID`.

<a id="entry-c5a6210ed1175f"></a>

### `area_get_collision_layer(area: RID) → int`

Модификаторы `const`

Возвращает физический слой или слои, к которым принадлежит область, в виде битовой маски.

<a id="entry-6f8fdbd9d96438"></a>

### `area_get_collision_mask(area: RID) → int`

Модификаторы `const`

Возвращает физический слой или слои, с которыми может контактировать область, в виде битовой маски.

<a id="entry-9470bbf0bd2da7"></a>

### `area_get_object_instance_id(area: RID) → int`

Модификаторы `const`

Возвращает `ObjectID`, прикрепленный к области. Используйте `@GlobalScope.instance_from_id`, чтобы извлечь [Object](type-Object.md) из ненулевого `ObjectID`.

<a id="entry-87f10a92ee255c"></a>

### `area_get_param(area: RID, param: int) → Variant`

Модификаторы `const`

Аргумент `param` · Перечисление `PhysicsServer2D.AreaParameter`

Возвращает значение заданного параметра площади.

<a id="entry-921b9997e1433a"></a>

### `area_get_shape(area: RID, shape_idx: int) → RID`

Модификаторы `const`

Возвращает [RID](type-RID.md) фигуры с указанным индексом в массиве фигур области.

<a id="entry-a9a49f637466e8"></a>

### `area_get_shape_count(area: RID) → int`

Модификаторы `const`

Возвращает количество фигур, добавленных в область.

<a id="entry-74800489489caa"></a>

### `area_get_shape_transform(area: RID, shape_idx: int) → Transform2D`

Модификаторы `const`

Возвращает матрицу локального преобразования фигуры с заданным индексом в массиве фигур области.

<a id="entry-f255417f0ea82b"></a>

### `area_get_space(area: RID) → RID`

Модификаторы `const`

Возвращает [RID](type-RID.md) пространства, назначенного области. Возвращает пустой [RID](type-RID.md), если пространство не назначено.

<a id="entry-9338f3715bae45"></a>

### `area_get_transform(area: RID) → Transform2D`

Модификаторы `const`

Возвращает матрицу преобразования области.

<a id="entry-166fde13738c74"></a>

### `area_remove_shape(area: RID, shape_idx: int) → void`

Удаляет фигуру с указанным индексом из массива фигур области. Сама фигура не удаляется, поэтому ее можно использовать в другом месте или добавить обратно позже. В результате этой операции у фигур области, которые имели индексы выше `shape_idx`, индекс будет уменьшен на единицу.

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

Назначает область одному или нескольким физическим слоям с помощью битовой маски.

<a id="entry-4ab3cb4c119f7b"></a>

### `area_set_collision_mask(area: RID, mask: int) → void`

Устанавливает, какие физические слои будет отслеживать область, с помощью битовой маски.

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

Устанавливает, является ли область контролируемой или нет. Если `monitorable` имеет значение `true`, обратный вызов мониторинга области других областей будет вызван, когда эта область входит в них или выходит из них.

<a id="entry-e1bcb3aba042a0"></a>

### `area_set_param(area: RID, param: int, value: Variant) → void`

Аргумент `param` · Перечисление `PhysicsServer2D.AreaParameter`

Устанавливает значение заданного параметра области.

<a id="entry-466e02550ab0e9"></a>

### `area_set_shape(area: RID, shape_idx: int, shape: RID) → void`

Заменяет форму области по указанному индексу на другую форму, не влияя на свойства `transform` и `disabled` по тому же индексу.

<a id="entry-c4f5b6c5d81e32"></a>

### `area_set_shape_disabled(area: RID, shape_idx: int, disabled: bool) → void`

Устанавливает отключенное свойство формы области с заданным индексом. Если `disabled` равен `true`, то форма не будет обнаруживать никакие другие формы, входящие или выходящие из нее.

<a id="entry-7528656df9f2a2"></a>

### `area_set_shape_transform(area: RID, shape_idx: int, transform: Transform2D) → void`

Задает матрицу локального преобразования формы области с заданным индексом.

<a id="entry-7d03d7ea8ddaa1"></a>

### `area_set_space(area: RID, space: RID) → void`

Добавляет область к указанному пространству после удаления области из ранее назначенного пространства (если таковое имеется).
**Примечание:** Чтобы удалить область из пространства без немедленного добавления ее обратно в другое место, используйте `PhysicsServer2D.area_set_space(area, RID())`.

<a id="entry-c012f17cd79f8f"></a>

### `area_set_transform(area: RID, transform: Transform2D) → void`

Задает матрицу преобразования области.

<a id="entry-2e9457185c58a6"></a>

### `body_add_collision_exception(body: RID, excepted_body: RID) → void`

Добавляет `excepted_body` в список исключений столкновений тела, чтобы столкновения с ним игнорировались.

<a id="entry-b0370a73a36cf3"></a>

### `body_add_constant_central_force(body: RID, force: Vector2) → void`

Добавляет постоянную направленную силу к телу. Сила не влияет на вращение. Сила остается приложенной с течением времени, пока не будет очищена с помощью `PhysicsServer2D.body_set_constant_force(body, Vector2(0, 0))`. 
Это эквивалентно использованию `body_add_constant_force` в центре масс тела.

<a id="entry-803144bd8cdf8e"></a>

### `body_add_constant_force(body: RID, force: Vector2, position: Vector2 = Vector2(0, 0)) → void`

Добавляет постоянную позиционную силу к телу. Сила может влиять на вращение, если `position` отличается от центра масс тела. Сила остается приложенной с течением времени, пока не будет очищена с помощью `PhysicsServer2D.body_set_constant_force(body, Vector2(0, 0))`.
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-80e54b117d6128"></a>

### `body_add_constant_torque(body: RID, torque: float) → void`

Добавляет постоянную вращательную силу к телу. Сила не влияет на положение. Сила остается приложенной с течением времени, пока не будет очищена с помощью `PhysicsServer2D.body_set_constant_torque(body, 0)`.

<a id="entry-97df791cc932df"></a>

### `body_add_shape(body: RID, shape: RID, transform: Transform2D = Transform2D(1, 0, 0, 1, 0, 0), disabled: bool = false) → void`

Добавляет фигуру к области с заданным локальным преобразованием. Фигура (вместе со своими свойствами `transform` и `disabled`) добавляется в массив фигур, а фигуры тела обычно ссылаются по их индексу в этом массиве.

<a id="entry-bf752d9bd2f3a2"></a>

### `body_apply_central_force(body: RID, force: Vector2) → void`

Применяет направленную силу к телу в центре масс тела. Сила не влияет на вращение. Сила зависит от времени и должна применяться при каждом обновлении физики.
Это эквивалентно использованию `body_apply_force` в центре масс тела.

<a id="entry-af25f40231c31f"></a>

### `body_apply_central_impulse(body: RID, impulse: Vector2) → void`

Применяет направленный импульс к телу в центре масс тела. Импульс не влияет на вращение.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
Это эквивалентно использованию `body_apply_impulse` в центре масс тела.

<a id="entry-458dcd1cdec80b"></a>

### `body_apply_force(body: RID, force: Vector2, position: Vector2 = Vector2(0, 0)) → void`

Применяет позиционированную силу к телу. Сила может влиять на вращение, если `position` отличается от центра масс тела. Сила зависит от времени и должна применяться при каждом обновлении физики.
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-1a9e20b3e479ef"></a>

### `body_apply_impulse(body: RID, impulse: Vector2, position: Vector2 = Vector2(0, 0)) → void`

Применяет позиционированный импульс к телу. Импульс может влиять на вращение, если `position` отличается от центра масс тела.
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").
`position` — это смещение от начала координат тела в глобальных координатах.

<a id="entry-920591af9d9e05"></a>

### `body_apply_torque(body: RID, torque: float) → void`

Применяет вращательную силу к телу. Сила не влияет на положение. Сила зависит от времени и должна применяться при каждом обновлении физики.

<a id="entry-acaf0c50ad0659"></a>

### `body_apply_torque_impulse(body: RID, impulse: float) → void`

Применяет вращательный импульс к телу. Импульс не влияет на положение. 
Импульс не зависит от времени! Применение импульса в каждом кадре приведет к силе, зависящей от частоты кадров. По этой причине его следует использовать только при моделировании одноразовых ударов (в противном случае используйте функции "_force").

<a id="entry-3bfd874951b9c1"></a>

### `body_attach_canvas_instance_id(body: RID, id: int) → void`

Прикрепляет `ObjectID` холста к телу. Используйте `Object.get_instance_id`, чтобы получить `ObjectID` [CanvasLayer](type-CanvasLayer.md).

<a id="entry-829ab3b1862282"></a>

### `body_attach_object_instance_id(body: RID, id: int) → void`

Прикрепляет `ObjectID`, из [Object](type-Object.md), к телу. Используйте `Object.get_instance_id`, чтобы получить `ObjectID` [CollisionObject2D](type-CollisionObject2D.md).

<a id="entry-aa71789c8dc134"></a>

### `body_clear_shapes(body: RID) → void`

Удаляет все фигуры из тела. Это не удаляет сами фигуры, поэтому их можно продолжать использовать в другом месте или добавлять обратно позже.

<a id="entry-a5b95e3708b669"></a>

### `body_create() → RID`

Создает объект 2D-тела на физическом сервере и возвращает [RID](type-RID.md), который его идентифицирует. Настройки по умолчанию для созданной области включают слой столкновения и маску, установленные на `1`, и режим тела, установленный на `BODY_MODE_RIGID`.
Используйте `body_add_shape`, чтобы добавить к нему формы, используйте `body_set_state`, чтобы задать его преобразование, и используйте `body_set_space`, чтобы добавить тело в пространство.

<a id="entry-56e56ea5658c5a"></a>

### `body_get_canvas_instance_id(body: RID) → int`

Модификаторы `const`

Возвращает `ObjectID` холста, прикрепленного к телу. Используйте `@GlobalScope.instance_from_id`, чтобы получить [CanvasLayer](type-CanvasLayer.md) из ненулевого `ObjectID`.

<a id="entry-2c61dcd4b7eab9"></a>

### `body_get_collision_layer(body: RID) → int`

Модификаторы `const`

Возвращает физический слой или слои, к которым принадлежит тело, в виде битовой маски.

<a id="entry-a7a145c6c28ce1"></a>

### `body_get_collision_mask(body: RID) → int`

Модификаторы `const`

Возвращает физический слой или слои, с которыми может сталкиваться тело, в виде битовой маски.

<a id="entry-24000b00478ec0"></a>

### `body_get_collision_priority(body: RID) → float`

Модификаторы `const`

Возвращает приоритет столкновения тела. Используется в фазе депенетирования `body_test_motion`. Чем выше приоритет, тем ниже будет проникновение в тело.

<a id="entry-409c6112d00f33"></a>

### `body_get_constant_force(body: RID) → Vector2`

Модификаторы `const`

Возвращает общую постоянную позиционную силу тела, применяемую во время каждого обновления физики.
См. `body_add_constant_force` и `body_add_constant_central_force`.

<a id="entry-37411de5afc709"></a>

### `body_get_constant_torque(body: RID) → float`

Модификаторы `const`

Возвращает общую постоянную вращательную силу тела, применяемую во время каждого обновления физики.
См. `body_add_constant_torque`.

<a id="entry-4e2aa0dddf2618"></a>

### `body_get_continuous_collision_detection_mode(body: RID) → int`

Модификаторы `const`

Перечисление результата `PhysicsServer2D.CCDMode`

Возвращает режим непрерывного обнаружения столкновений тела.

<a id="entry-b0128028f972ea"></a>

### `body_get_direct_state(body: RID) → PhysicsDirectBodyState2D`

Возвращает [PhysicsDirectBodyState2D](type-PhysicsDirectBodyState2D.md) тела. Возвращает `null`, если тело уничтожено или не назначено пространству.

<a id="entry-249fad725ac708"></a>

### `body_get_max_contacts_reported(body: RID) → int`

Модификаторы `const`

Возвращает максимальное количество контактов, о которых может сообщить тело. См. `body_set_max_contacts_reported`.

<a id="entry-06a817387e3a07"></a>

### `body_get_mode(body: RID) → int`

Модификаторы `const`

Перечисление результата `PhysicsServer2D.BodyMode`

Возвращает режим тела.

<a id="entry-7b0ee443aa588a"></a>

### `body_get_object_instance_id(body: RID) → int`

Модификаторы `const`

Возвращает `ObjectID`, прикрепленный к телу. Используйте `@GlobalScope.instance_from_id`, чтобы извлечь [Object](type-Object.md) из ненулевого `ObjectID`.

<a id="entry-07b28a60686181"></a>

### `body_get_param(body: RID, param: int) → Variant`

Модификаторы `const`

Аргумент `param` · Перечисление `PhysicsServer2D.BodyParameter`

Возвращает значение указанного параметра тела.

<a id="entry-d5b85ea1100ea6"></a>

### `body_get_shape(body: RID, shape_idx: int) → RID`

Модификаторы `const`

Возвращает [RID](type-RID.md) фигуры с указанным индексом в массиве фигур тела.

<a id="entry-729c7b983feb7b"></a>

### `body_get_shape_count(body: RID) → int`

Модификаторы `const`

Возвращает количество фигур, добавленных к телу.

<a id="entry-304a99bc535bf4"></a>

### `body_get_shape_transform(body: RID, shape_idx: int) → Transform2D`

Модификаторы `const`

Возвращает матрицу локального преобразования фигуры с заданным индексом в массиве фигур области.

<a id="entry-a9bf2fc0a3175c"></a>

### `body_get_space(body: RID) → RID`

Модификаторы `const`

Возвращает [RID](type-RID.md) пространства, назначенного телу. Возвращает пустой [RID](type-RID.md), если пространство не назначено.

<a id="entry-2bd6f250ba3e0d"></a>

### `body_get_state(body: RID, state: int) → Variant`

Модификаторы `const`

Аргумент `state` · Перечисление `PhysicsServer2D.BodyState`

Возвращает значение заданного состояния тела.

<a id="entry-253b4700e72f52"></a>

### `body_is_omitting_force_integration(body: RID) → bool`

Модификаторы `const`

Возвращает `true`, если тело пропускает стандартную интеграцию силы. См. `body_set_omit_force_integration`.

<a id="entry-08c0b476c9d5a3"></a>

### `body_remove_collision_exception(body: RID, excepted_body: RID) → void`

Удаляет `excepted_body` из списка исключений столкновений тела, так что столкновения с ним больше не игнорируются.

<a id="entry-fdb0ac1ba7d725"></a>

### `body_remove_shape(body: RID, shape_idx: int) → void`

Удаляет фигуру с указанным индексом из массива фигур тела. Сама фигура не удаляется, поэтому ее можно использовать в другом месте или добавить обратно позже. В результате этой операции у фигур тела, которые имели индексы выше `shape_idx`, индекс будет уменьшен на единицу.

<a id="entry-0f44a645be6ae3"></a>

### `body_reset_mass_properties(body: RID) → void`

Восстанавливает инерцию и центр масс тела по умолчанию на основе его форм. Это отменяет любые пользовательские значения, ранее заданные с помощью `body_set_param`.

<a id="entry-4e28f4b207a5d0"></a>

### `body_set_axis_velocity(body: RID, axis_velocity: Vector2) → void`

Изменяет линейную скорость тела таким образом, что ее проекция на ось `axis_velocity.normalized()` равна в точности `axis_velocity.length()`. Это полезно для прыжкового поведения.

<a id="entry-924b3a658ac175"></a>

### `body_set_collision_layer(body: RID, layer: int) → void`

Устанавливает физический слой или слои, к которым принадлежит тело, с помощью битовой маски.

<a id="entry-899916dab7c6db"></a>

### `body_set_collision_mask(body: RID, mask: int) → void`

Устанавливает физический слой или слои, с которыми может сталкиваться тело, с помощью битовой маски.

<a id="entry-99a0920248c291"></a>

### `body_set_collision_priority(body: RID, priority: float) → void`

Устанавливает приоритет столкновения тела. Используется в фазе депенетирования `body_test_motion`. Чем выше приоритет, тем ниже будет проникновение в тело.

<a id="entry-15c0e14bca1287"></a>

### `body_set_constant_force(body: RID, force: Vector2) → void`

Устанавливает общую постоянную позиционную силу тела, применяемую во время каждого обновления физики.
См. `body_add_constant_force` и `body_add_constant_central_force`.

<a id="entry-a8f70b8d5c483d"></a>

### `body_set_constant_torque(body: RID, torque: float) → void`

Устанавливает общую постоянную вращательную силу тела, применяемую во время каждого обновления физики.
См. `body_add_constant_torque`.

<a id="entry-32038c7136034a"></a>

### `body_set_continuous_collision_detection_mode(body: RID, mode: int) → void`

Аргумент `mode` · Перечисление `PhysicsServer2D.CCDMode`

Устанавливает режим непрерывного обнаружения столкновений.
Непрерывное обнаружение столкновений пытается предсказать, где движущееся тело столкнется между обновлениями физики, вместо того, чтобы перемещать его и корректировать его движение в случае столкновения.

<a id="entry-1c4edb7179ecfb"></a>

### `body_set_force_integration_callback(body: RID, callable: Callable, userdata: Variant = null) → void`

Устанавливает функцию обратного вызова интегрирования силы тела на `callable`. Используйте пустой [Callable](type-Callable.md) (`Callable()`), чтобы очистить пользовательский обратный вызов.
Функция `callable` будет вызываться каждый физический тик перед стандартным интегрированием силы (см. `body_set_omit_force_integration`). Ее можно использовать, например, для обновления линейной и угловой скорости тела на основе контакта с другими телами.
Если `userdata` не является `null`, функция `callable` должна принимать следующие два параметра:
1. `state`: [PhysicsDirectBodyState2D](type-PhysicsDirectBodyState2D.md), используемый для получения и изменения состояния тела,
2. `userdata`: [Variant](type-Variant.md); ее значением будет `userdata`, переданный в этот метод.
Если `userdata` равен `null`, то `callable` должен принимать только параметр `state`.

<a id="entry-9fbac8595a9e6b"></a>

### `body_set_max_contacts_reported(body: RID, amount: int) → void`

Устанавливает максимальное количество контактов, о которых может сообщить тело. Если `amount` больше нуля, то тело будет отслеживать не более этого количества контактов с другими телами.

<a id="entry-8a9247b094d94d"></a>

### `body_set_mode(body: RID, mode: int) → void`

Аргумент `mode` · Перечисление `PhysicsServer2D.BodyMode`

Устанавливает режим тела.

<a id="entry-1c00ed0e603bd9"></a>

### `body_set_omit_force_integration(body: RID, enable: bool) → void`

Устанавливает, будет ли тело пропускать стандартную интеграцию силы. Если `enable` равно `true`, тело не будет автоматически использовать приложенные силы, крутящие моменты и демпфирование для обновления линейной и угловой скорости тела. В этом случае `body_set_force_integration_callback` можно использовать для ручного обновления линейной и угловой скорости.
Этот метод вызывается, когда задано свойство `RigidBody2D.custom_integrator`.

<a id="entry-ada0103abaf9ae"></a>

### `body_set_param(body: RID, param: int, value: Variant) → void`

Аргумент `param` · Перечисление `PhysicsServer2D.BodyParameter`

Устанавливает значение указанного параметра тела.

<a id="entry-6586b34f357c76"></a>

### `body_set_shape(body: RID, shape_idx: int, shape: RID) → void`

Заменяет форму тела по указанному индексу на другую форму, не влияя на свойства `transform`, `disabled` и одностороннего столкновения по тому же индексу.

<a id="entry-2e73185f683b09"></a>

### `body_set_shape_as_one_way_collision(body: RID, shape_idx: int, enable: bool, margin: float, direction: Vector2 = Vector2(0, 1)) → void`

Задает свойства одностороннего столкновения формы тела с заданным индексом. Если `enable` равно `true`, направление одностороннего столкновения, заданное `direction` в локальном пространстве формы (то есть `body_get_shape_transform(body, shape_idx).basis_xform(direction).normalized()` в локальном пространстве тела), будет использоваться для игнорирования столкновений с формой в противоположном направлении и для обеспечения депенетрации кинематических тел в этом направлении.

<a id="entry-403da5e39cfc19"></a>

### `body_set_shape_disabled(body: RID, shape_idx: int, disabled: bool) → void`

Устанавливает отключенное свойство формы тела с заданным индексом. Если `disabled` равен `true`, то форма будет игнорироваться при всех обнаружениях столкновений.

<a id="entry-4840eb8cbd549b"></a>

### `body_set_shape_transform(body: RID, shape_idx: int, transform: Transform2D) → void`

Задает локальную матрицу преобразования формы тела с заданным индексом.

<a id="entry-b0b951a4f425a4"></a>

### `body_set_space(body: RID, space: RID) → void`

Добавляет тело в заданное пространство после удаления тела из ранее назначенного пространства (если оно есть). Если режим тела установлен на `BODY_MODE_RIGID`, то добавление тела в пространство будет иметь следующие дополнительные эффекты:
- Если параметр `BODY_PARAM_CENTER_OF_MASS` никогда не был задан явно, то значение этого параметра будет пересчитано на основе форм тела.
- Если параметр `BODY_PARAM_INERTIA` установлен на значение `<= 0.0`, то значение этого параметра будет пересчитано на основе форм тела, массы и центра масс.
**Примечание:** Чтобы удалить тело из пространства, не добавляя его обратно в другое место, используйте `PhysicsServer2D.body_set_space(body, RID())`.

<a id="entry-d794783e12c30e"></a>

### `body_set_state(body: RID, state: int, value: Variant) → void`

Аргумент `state` · Перечисление `PhysicsServer2D.BodyState`

Устанавливает значение состояния тела.
**Примечание:** Изменение состояния не вступает в силу немедленно. Состояние изменится в следующем физическом кадре.

<a id="entry-fa3d8eef24d07a"></a>

### `body_set_state_sync_callback(body: RID, callable: Callable) → void`

Устанавливает функцию обратного вызова синхронизации состояния тела на `callable`. Используйте пустой [Callable](type-Callable.md) (`Callable()`), чтобы очистить обратный вызов.
Функция `callable` будет вызываться каждый физический кадр, предполагая, что тело было активно во время предыдущего физического тика, и может использоваться для получения последнего состояния с физического сервера.
Функция `callable` должна принимать следующие параметры:
1. `state`: [PhysicsDirectBodyState2D](type-PhysicsDirectBodyState2D.md), используемый для получения состояния тела.

<a id="entry-52a807c7937570"></a>

### `body_test_motion(body: RID, parameters: PhysicsTestMotionParameters2D, result: PhysicsTestMotionResult2D = null) → bool`

Возвращает `true`, если столкновение возникнет в результате перемещения тела по вектору движения из заданной точки в пространстве. См. [PhysicsTestMotionParameters2D](type-PhysicsTestMotionParameters2D.md) для доступных параметров движения. При желании можно передать объект [PhysicsTestMotionResult2D](type-PhysicsTestMotionResult2D.md), который будет использоваться для хранения информации о полученном столкновении.

<a id="entry-d15d3e405e9f31"></a>

### `capsule_shape_create() → RID`

Создает форму капсулы 2D на физическом сервере и возвращает [RID](type-RID.md), который ее идентифицирует. Используйте `shape_set_data`, чтобы задать высоту и радиус капсулы.

<a id="entry-6564a9a4ba0624"></a>

### `circle_shape_create() → RID`

Создает 2D-круг на физическом сервере и возвращает [RID](type-RID.md), который его идентифицирует. Используйте `shape_set_data`, чтобы задать радиус круга.

<a id="entry-d0ca73be8d577e"></a>

### `concave_polygon_shape_create() → RID`

Создает 2D вогнутую многоугольную форму на физическом сервере и возвращает [RID](type-RID.md), который ее идентифицирует. Используйте `shape_set_data`, чтобы задать сегменты вогнутого многоугольника.

<a id="entry-b65bed24608917"></a>

### `convex_polygon_shape_create() → RID`

Создает 2D выпуклую многоугольную форму на физическом сервере и возвращает [RID](type-RID.md), который ее идентифицирует. Используйте `shape_set_data` для установки точек выпуклого многоугольника.

<a id="entry-c47346187fa750"></a>

### `damped_spring_joint_get_param(joint: RID, param: int) → float`

Модификаторы `const`

Аргумент `param` · Перечисление `PhysicsServer2D.DampedSpringParam`

Возвращает значение заданного параметра демпфированного пружинного соединения (spring joint).

<a id="entry-631d9d66ee0e7a"></a>

### `damped_spring_joint_set_param(joint: RID, param: int, value: float) → void`

Аргумент `param` · Перечисление `PhysicsServer2D.DampedSpringParam`

Устанавливает значение заданного параметра демпфированного пружинного соединения (spring joint).

<a id="entry-32a8063c42b8b4"></a>

### `free_rid(rid: RID) → void`

Уничтожает любой из объектов, созданных PhysicsServer2D. Если переданный [RID](type-RID.md) не является одним из объектов, которые могут быть созданы PhysicsServer2D, на консоль будет выведена ошибка.

<a id="entry-e6479504dd2439"></a>

### `get_process_info(process_info: int) → int`

Аргумент `process_info` · Перечисление `PhysicsServer2D.ProcessInfo`

Возвращает значение состояния физического движка, заданное `process_info`.

<a id="entry-7a0be944c47006"></a>

### `joint_clear(joint: RID) → void`

Уничтожает соединение с указанным [RID](type-RID.md), создает новое неинициализированное соединение и заставляет [RID](type-RID.md) ссылаться на это новое соединение.

<a id="entry-2aa2d175201128"></a>

### `joint_create() → RID`

Создает 2D-соединение на физическом сервере и возвращает [RID](type-RID.md), который его идентифицирует. Чтобы задать тип соединения, используйте `joint_make_damped_spring`, `joint_make_groove` или `joint_make_pin`. Используйте `joint_set_param` для задания общих параметров соединения.

<a id="entry-c08a235715434d"></a>

### `joint_disable_collisions_between_bodies(joint: RID, disable: bool) → void`

Устанавливает, будут ли тела, прикрепленные к [Joint2D](type-Joint2D.md), сталкиваться друг с другом.

<a id="entry-bf1264f80af458"></a>

### `joint_get_param(joint: RID, param: int) → float`

Модификаторы `const`

Аргумент `param` · Перечисление `PhysicsServer2D.JointParam`

Возвращает значение указанного параметра соединения.

<a id="entry-3a3606d75dfd29"></a>

### `joint_get_type(joint: RID) → int`

Модификаторы `const`

Перечисление результата `PhysicsServer2D.JointType`

Возвращает тип соединения.

<a id="entry-a0ec626495ac75"></a>

### `joint_is_disabled_collisions_between_bodies(joint: RID) → bool`

Модификаторы `const`

Возвращает, будут ли тела, прикрепленные к [Joint2D](type-Joint2D.md), сталкиваться друг с другом.

<a id="entry-d151d188f238b9"></a>

### `joint_make_damped_spring(joint: RID, anchor_a: Vector2, anchor_b: Vector2, body_a: RID, body_b: RID = RID()) → void`

Делает сочленение демпфированным пружинным сочленением, прикрепленным в точке `anchor_a` (заданной в глобальных координатах) на теле `body_a` и в точке `anchor_b` (заданной в глобальных координатах) на теле `body_b`. Чтобы задать параметры, специфичные для демпфированной пружины, см. `damped_spring_joint_set_param`.

<a id="entry-853f97fa0fbab3"></a>

### `joint_make_groove(joint: RID, groove1_a: Vector2, groove2_a: Vector2, anchor_b: Vector2, body_a: RID = RID(), body_b: RID = RID()) → void`

Делает соединение пазовым.

<a id="entry-b6eabed4f6def1"></a>

### `joint_make_pin(joint: RID, anchor: Vector2, body_a: RID, body_b: RID = RID()) → void`

Делает сочленение штифтовым. Если `body_b` — пустой [RID](type-RID.md), то `body_a` прикрепляется к точке `anchor` (заданной в глобальных координатах); в противном случае `body_a` прикрепляется к `body_b` в точке `anchor` (заданной в глобальных координатах). Чтобы задать параметры, специфичные для штифтового сочленения, см. `pin_joint_set_param`.

<a id="entry-90ab5ec7e9ad09"></a>

### `joint_set_param(joint: RID, param: int, value: float) → void`

Аргумент `param` · Перечисление `PhysicsServer2D.JointParam`

Устанавливает значение указанного параметра соединения.

<a id="entry-0f06069aa170d7"></a>

### `pin_joint_get_flag(joint: RID, flag: int) → bool`

Модификаторы `const`

Аргумент `flag` · Перечисление `PhysicsServer2D.PinJointFlag`

Получает флаг штифтового соединения (pin joint).

<a id="entry-a338a8b7c2b30d"></a>

### `pin_joint_get_param(joint: RID, param: int) → float`

Модификаторы `const`

Аргумент `param` · Перечисление `PhysicsServer2D.PinJointParam`

Возвращает значение параметра штифтового соединения (pin joint).

<a id="entry-220382521aafa0"></a>

### `pin_joint_set_flag(joint: RID, flag: int, enabled: bool) → void`

Аргумент `flag` · Перечисление `PhysicsServer2D.PinJointFlag`

Устанавливает флаг штифтового соединения (pin joint).

<a id="entry-f60db7c04062c3"></a>

### `pin_joint_set_param(joint: RID, param: int, value: float) → void`

Аргумент `param` · Перечисление `PhysicsServer2D.PinJointParam`

Устанавливает параметр штифтового соединения.

<a id="entry-0f0751b19cae4e"></a>

### `rectangle_shape_create() → RID`

Создает 2D-прямоугольную форму на физическом сервере и возвращает [RID](type-RID.md), который ее идентифицирует. Используйте `shape_set_data`, чтобы задать половинные размеры прямоугольника.

<a id="entry-1a92973c8c7fc6"></a>

### `segment_shape_create() → RID`

Создает форму 2D-сегмента на физическом сервере и возвращает [RID](type-RID.md), который его идентифицирует. Используйте `shape_set_data`, чтобы задать начальную и конечную точки сегмента.

<a id="entry-72f318f26d712b"></a>

### `separation_ray_shape_create() → RID`

Создает форму луча разделения 2D на физическом сервере и возвращает [RID](type-RID.md), который ее идентифицирует. Используйте `shape_set_data`, чтобы задать свойства формы `length` и `slide_on_slope`.

<a id="entry-81f6bc059fd77b"></a>

### `set_active(active: bool) → void`

Активирует или деактивирует сервер 2D-физики. Если `active` равен `false`, то сервер физики не будет ничего делать на своем шаге физики.

<a id="entry-9b93f68cc0dbb8"></a>

### `shape_get_data(shape: RID) → Variant`

Модификаторы `const`

Возвращает данные формы, которые определяют конфигурацию формы, например, полупространства прямоугольника или сегменты вогнутой формы. См. `shape_set_data` для точного формата этих данных в каждом случае.

<a id="entry-83f283ed83484a"></a>

### `shape_get_type(shape: RID) → int`

Модификаторы `const`

Перечисление результата `PhysicsServer2D.ShapeType`

Возвращает тип фигуры.

<a id="entry-191513dcbd57b7"></a>

### `shape_set_data(shape: RID, data: Variant) → void`

Устанавливает данные формы, которые определяют конфигурацию формы. `data`, которые необходимо передать, зависят от типа формы (см. `shape_get_type`):
- `SHAPE_WORLD_BOUNDARY`: массив длины два, содержащий направление [Vector2](type-Vector2.md) `normal` и расстояние [float](type-float.md) `d`,
- `SHAPE_SEPARATION_RAY`: словарь, содержащий ключ `length` со значением [float](type-float.md) и ключ `slide_on_slope` со значением [bool](type-bool.md),
- `SHAPE_SEGMENT`: [Rect2](type-Rect2.md) `rect`, содержащий первую точку сегмента в `rect.position` и вторую точку сегмента в `rect.size`,
- `SHAPE_CIRCLE`: [float](type-float.md) `radius`,
- `SHAPE_RECTANGLE`: [Vector2](type-Vector2.md) `half_extents`,
- `SHAPE_CAPSULE`: массив длиной два (или [Vector2](type-Vector2.md)), содержащий [float](type-float.md) `height (высоту)` и [float](type-float.md) `radius (радиус)`,
- `SHAPE_CONVEX_POLYGON`: либо [PackedVector2Array](type-PackedVector2Array.md) точек, определяющих выпуклый многоугольник в порядке против часовой стрелки (внешняя нормаль по часовой стрелке каждого сегмента, образованного последовательными точками, вычисляется внутренне), либо [PackedFloat32Array](type-PackedFloat32Array.md) длины, кратной четырем, так что каждый кортеж из 4 [float](type-float.md) содержит координаты точки, за которыми следуют координаты вектора внешней нормали по часовой стрелке к сегменту между текущей точкой и следующей точкой,
- `SHAPE_CONCAVE_POLYGON`: [PackedVector2Array](type-PackedVector2Array.md) длины, делящейся на два (каждая пара точек образует один сегмент).
**Предупреждение:** В случае `SHAPE_CONVEX_POLYGON` этот метод не проверяет, действительно ли предоставленные точки образуют выпуклый многоугольник (в отличие от свойства `CollisionPolygon2D.polygon`).

<a id="entry-5f3649ba77f526"></a>

### `space_create() → RID`

Создает 2D-пространство на физическом сервере и возвращает [RID](type-RID.md), который его идентифицирует. Пространство содержит тела и области и управляет пошаговым выполнением физической симуляции объектов в нем.

<a id="entry-4b649659bc6ab9"></a>

### `space_get_direct_state(space: RID) → PhysicsDirectSpaceState2D`

Возвращает состояние пространства, [PhysicsDirectSpaceState2D](type-PhysicsDirectSpaceState2D.md). Этот объект может использоваться для запросов на столкновение/пересечение.

<a id="entry-ab556653c47b65"></a>

### `space_get_param(space: RID, param: int) → float`

Модификаторы `const`

Аргумент `param` · Перечисление `PhysicsServer2D.SpaceParameter`

Возвращает значение указанного параметра пространства.

<a id="entry-a1976f1ccc94a5"></a>

### `space_is_active(space: RID) → bool`

Модификаторы `const`

Возвращает `true`, если пространство активно.

<a id="entry-98bceea457e037"></a>

### `space_set_active(space: RID, active: bool) → void`

Активирует или деактивирует пространство. Если `active` равен `false`, то физический сервер не будет ничего делать с этим пространством на своем физическом шаге.

<a id="entry-f724a1a3f47780"></a>

### `space_set_param(space: RID, param: int, value: float) → void`

Аргумент `param` · Перечисление `PhysicsServer2D.SpaceParameter`

Устанавливает значение указанного параметра пространства.

<a id="entry-a011883d8a681f"></a>

### `world_boundary_shape_create() → RID`

Создает форму границы 2D-мира на физическом сервере и возвращает [RID](type-RID.md), который ее идентифицирует. Используйте `shape_set_data`, чтобы задать нормальное направление формы и свойства расстояния.

## Константы и перечисления

<a id="entry-4bcebd0a186cf0"></a>

### `SPACE_PARAM_CONTACT_RECYCLE_RADIUS`

Значение `0` · Перечисление `SpaceParameter`

Константа для установки/получения максимального расстояния, на которое должна переместиться пара тел, прежде чем их статус столкновения придется пересчитать. Значение этого параметра по умолчанию — `ProjectSettings.physics/2d/solver/contact_recycle_radius`.

<a id="entry-d3632501f24ab2"></a>

### `SPACE_PARAM_CONTACT_MAX_SEPARATION`

Значение `1` · Перечисление `SpaceParameter`

Константа для установки/получения максимального расстояния между фигурами, на котором они могут находиться, прежде чем они будут считаться разделенными, а контакт будет отброшен. Значение этого параметра по умолчанию — `ProjectSettings.physics/2d/solver/contact_max_separation`.

<a id="entry-93c7093245f11a"></a>

### `SPACE_PARAM_CONTACT_MAX_ALLOWED_PENETRATION`

Значение `2` · Перечисление `SpaceParameter`

Константа для установки/получения максимального расстояния, на которое фигура может проникнуть в другую фигуру, прежде чем это будет считаться столкновением. Значение этого параметра по умолчанию — `ProjectSettings.physics/2d/solver/contact_max_allowed_penetration`.

<a id="entry-5f707e4c0e9992"></a>

### `SPACE_PARAM_CONTACT_DEFAULT_BIAS`

Значение `3` · Перечисление `SpaceParameter`

Константа для установки/получения смещения решателя по умолчанию для всех физических контактов. Смещение решателя — это фактор, контролирующий, насколько два объекта «отскакивают» после наложения, чтобы избежать их оставления в этом состоянии из-за числовой неточности. Значение этого параметра по умолчанию — `ProjectSettings.physics/2d/solver/default_contact_bias`.

<a id="entry-38c46e076a66c2"></a>

### `SPACE_PARAM_BODY_LINEAR_VELOCITY_SLEEP_THRESHOLD`

Значение `4` · Перечисление `SpaceParameter`

Константа для установки/получения пороговой линейной скорости активности. Тело, отмеченное как потенциально неактивное как для линейной, так и для угловой скорости, будет переведено в спящий режим по истечении указанного времени. Значение этого параметра по умолчанию — `ProjectSettings.physics/2d/sleep_threshold_linear`.

<a id="entry-e87eeffec4754a"></a>

### `SPACE_PARAM_BODY_ANGULAR_VELOCITY_SLEEP_THRESHOLD`

Значение `5` · Перечисление `SpaceParameter`

Константа для установки/получения пороговой угловой скорости активности. Тело, отмеченное как потенциально неактивное как для линейной, так и для угловой скорости, будет переведено в спящий режим по истечении указанного времени. Значение этого параметра по умолчанию — `ProjectSettings.physics/2d/sleep_threshold_angular`.

<a id="entry-36effbb5d8059f"></a>

### `SPACE_PARAM_BODY_TIME_TO_SLEEP`

Значение `6` · Перечисление `SpaceParameter`

Константа для установки/получения максимального времени активности. Тело, отмеченное как потенциально неактивное как для линейной, так и для угловой скорости, будет переведено в спящий режим по истечении этого времени. Значение этого параметра по умолчанию — `ProjectSettings.physics/2d/time_before_sleep`.

<a id="entry-77bddec5e71822"></a>

### `SPACE_PARAM_CONSTRAINT_DEFAULT_BIAS`

Значение `7` · Перечисление `SpaceParameter`

Константа для установки/получения смещения решателя по умолчанию для всех физических ограничений. Смещение решателя — это фактор, контролирующий, насколько два объекта «отскакивают» после нарушения ограничения, чтобы не оставлять их в этом состоянии из-за числовой неточности. Значение этого параметра по умолчанию — `ProjectSettings.physics/2d/solver/default_constraint_bias`.

<a id="entry-31ec8fcdcfba56"></a>

### `SPACE_PARAM_SOLVER_ITERATIONS`

Значение `8` · Перечисление `SpaceParameter`

Константа для установки/получения количества итераций решателя для всех контактов и ограничений. Чем больше количество итераций, тем точнее будут столкновения. Однако большее количество итераций требует большей мощности ЦП, что может снизить производительность. Значение этого параметра по умолчанию — `ProjectSettings.physics/2d/solver/solver_iterations`.

<a id="entry-0e40edf340e8f1"></a>

### `SHAPE_WORLD_BOUNDARY`

Значение `0` · Перечисление `ShapeType`

Это константа для создания форм границ мира. Форма границ мира — это *бесконечная* линия с начальной точкой и нормалью. Таким образом, ее можно использовать для проверок спереди/сзади.

<a id="entry-a761dbf6f49743"></a>

### `SHAPE_SEPARATION_RAY`

Значение `1` · Перечисление `ShapeType`

Это константа для создания форм разделительного луча. Разделительный луч определяется длиной и отделяет себя от того, что касается его дальней конечной точки. Полезно для контроллеров персонажей.

<a id="entry-fa3ae7ad952a44"></a>

### `SHAPE_SEGMENT`

Значение `2` · Перечисление `ShapeType`

Это константа для создания сегментных форм. Сегментная форма — это *конечная* линия от точки A до точки B. Ее можно проверить на пересечения.

<a id="entry-893333928f6520"></a>

### `SHAPE_CIRCLE`

Значение `3` · Перечисление `ShapeType`

Это константа для создания круговых форм. Круговая форма имеет только радиус. Ее можно использовать для пересечений и внутренних/внешних проверок.

<a id="entry-debb52e7a2ad21"></a>

### `SHAPE_RECTANGLE`

Значение `4` · Перечисление `ShapeType`

Это константа для создания прямоугольных форм. Прямоугольная форма определяется шириной и высотой. Ее можно использовать для пересечений и внутренних/внешних проверок.

<a id="entry-e618b6d6882354"></a>

### `SHAPE_CAPSULE`

Значение `5` · Перечисление `ShapeType`

Это константа для создания форм капсул. Форма капсулы определяется радиусом и длиной. Ее можно использовать для пересечений и внутренних/внешних проверок.

<a id="entry-84c67c381d11b3"></a>

### `SHAPE_CONVEX_POLYGON`

Значение `6` · Перечисление `ShapeType`

Это константа для создания выпуклых многоугольных фигур. Многоугольник определяется списком точек. Его можно использовать для пересечений и внутренних/внешних проверок.

<a id="entry-0d1fc5862f0314"></a>

### `SHAPE_CONCAVE_POLYGON`

Значение `7` · Перечисление `ShapeType`

Это константа для создания вогнутых многоугольных фигур. Многоугольник определяется списком точек. Его можно использовать для проверки пересечений, но не для проверки внутри/снаружи.

<a id="entry-07fec8f8028494"></a>

### `SHAPE_CUSTOM`

Значение `8` · Перечисление `ShapeType`

Эта константа используется внутри движка. Любая попытка создать такую форму приведет к ошибке.

<a id="entry-b215e126f323d6"></a>

### `AREA_PARAM_GRAVITY_OVERRIDE_MODE`

Значение `0` · Перечисление `AreaParameter`

Константа для установки/получения режима переопределения гравитации в области. См. `AreaSpaceOverrideMode` для возможных значений. Значение этого параметра по умолчанию — `AREA_SPACE_OVERRIDE_DISABLED`.

<a id="entry-a47dc8100fb4bc"></a>

### `AREA_PARAM_GRAVITY`

Значение `1` · Перечисление `AreaParameter`

Константа для установки/получения силы гравитации в области. Значение этого параметра по умолчанию `9.80665`.

<a id="entry-b65d2abdf088d3"></a>

### `AREA_PARAM_GRAVITY_VECTOR`

Значение `2` · Перечисление `AreaParameter`

Константа для установки/получения вектора/центра гравитации в области. Значение этого параметра по умолчанию: `Vector2(0, -1)`.

<a id="entry-dac1e501aa8830"></a>

### `AREA_PARAM_GRAVITY_IS_POINT`

Значение `3` · Перечисление `AreaParameter`

Константа для установки/получения того, является ли вектор гравитации области направлением или центральной точкой. Значение этого параметра по умолчанию — `false`.

<a id="entry-b8408818c5fc71"></a>

### `AREA_PARAM_GRAVITY_POINT_UNIT_DISTANCE`

Значение `4` · Перечисление `AreaParameter`

Константа для установки/получения расстояния, на котором сила гравитации равна силе гравитации, контролируемой `AREA_PARAM_GRAVITY`. Например, на планете радиусом 100 пикселей с поверхностной гравитацией 4,0 px/s² установите гравитацию 4,0 и единичное расстояние 100,0. Гравитация будет спадать в соответствии с законом обратных квадратов, поэтому в этом примере на расстоянии 200 пикселей от центра гравитация будет 1,0 px/s² (в два раза больше расстояния, 1/4 гравитации), на расстоянии 50 пикселей она будет 16,0 px/s² (в два раза больше расстояния, 4x гравитации) и т. д.
Вышеуказанное верно только тогда, когда единичное расстояние является положительным числом. Когда единичное расстояние установлено равным 0,0, гравитация будет постоянной независимо от расстояния. Значение этого параметра по умолчанию равно `0.0`.

<a id="entry-6c107260dd4852"></a>

### `AREA_PARAM_LINEAR_DAMP_OVERRIDE_MODE`

Значение `5` · Перечисление `AreaParameter`

Константа для установки/получения режима переопределения линейного затухания в области. См. `AreaSpaceOverrideMode` для возможных значений. Значение этого параметра по умолчанию — `AREA_SPACE_OVERRIDE_DISABLED`.

<a id="entry-7b5ef29be8404d"></a>

### `AREA_PARAM_LINEAR_DAMP`

Значение `6` · Перечисление `AreaParameter`

Константа для установки/получения линейного коэффициента затухания области. Значение этого параметра по умолчанию `0.1`.

<a id="entry-0c65f12cedfe90"></a>

### `AREA_PARAM_ANGULAR_DAMP_OVERRIDE_MODE`

Значение `7` · Перечисление `AreaParameter`

Константа для установки/получения режима переопределения углового демпфирования в области. См. `AreaSpaceOverrideMode` для возможных значений. Значение этого параметра по умолчанию — `AREA_SPACE_OVERRIDE_DISABLED`.

<a id="entry-e683fb849f5e23"></a>

### `AREA_PARAM_ANGULAR_DAMP`

Значение `8` · Перечисление `AreaParameter`

Константа для установки/получения углового коэффициента затухания области. Значение этого параметра по умолчанию `1.0`.

<a id="entry-17d6cca1d21bf0"></a>

### `AREA_PARAM_PRIORITY`

Значение `9` · Перечисление `AreaParameter`

Константа для установки/получения приоритета (порядка обработки) области. Значение этого параметра по умолчанию `0`.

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

Константа для установки/получения коэффициента отскока тела. Значение этого параметра по умолчанию `0.0`.

<a id="entry-ab11873938da93"></a>

### `BODY_PARAM_FRICTION`

Значение `1` · Перечисление `BodyParameter`

Константа для установки/получения трения тела. Значение этого параметра по умолчанию `1.0`.

<a id="entry-bdbf5815845088"></a>

### `BODY_PARAM_MASS`

Значение `2` · Перечисление `BodyParameter`

Константа для установки/получения массы тела. Значение этого параметра по умолчанию — `1.0`. Если режим тела установлен на `BODY_MODE_RIGID`, то установка этого параметра будет иметь следующие дополнительные эффекты:
- Если параметр `BODY_PARAM_CENTER_OF_MASS` никогда не был задан явно, то значение этого параметра будет пересчитано на основе форм тела.
- Если параметр `BODY_PARAM_INERTIA` установлен на значение `<= 0.0`, то значение этого параметра будет пересчитано на основе форм тела, массы и центра масс.

<a id="entry-d1e24cb01cdd99"></a>

### `BODY_PARAM_INERTIA`

Значение `3` · Перечисление `BodyParameter`

Константа для установки/получения инерции тела. Значение этого параметра по умолчанию `0.0`. Если инерция тела установлена на значение `<= 0.0`, то инерция будет пересчитана на основе формы тела, массы и центра масс.

<a id="entry-c53c9729857e08"></a>

### `BODY_PARAM_CENTER_OF_MASS`

Значение `4` · Перечисление `BodyParameter`

Константа для установки/получения положения центра масс тела в его локальной системе координат. Значение этого параметра по умолчанию — `Vector2(0, 0)`. Если этот параметр не задан явно, он пересчитывается на основе формы тела при установке параметра `BODY_PARAM_MASS` или при вызове `body_set_space`.

<a id="entry-4952e816ca1820"></a>

### `BODY_PARAM_GRAVITY_SCALE`

Значение `5` · Перечисление `BodyParameter`

Константа для установки/получения множителя гравитации тела. Значение этого параметра по умолчанию `1.0`.

<a id="entry-84d30f08a9f27b"></a>

### `BODY_PARAM_LINEAR_DAMP_MODE`

Значение `6` · Перечисление `BodyParameter`

Константа для установки/получения линейного режима демпфирования тела. См. `BodyDampMode` для возможных значений. Значение этого параметра по умолчанию — `BODY_DAMP_MODE_COMBINE`.

<a id="entry-f711a6862edaaf"></a>

### `BODY_PARAM_ANGULAR_DAMP_MODE`

Значение `7` · Перечисление `BodyParameter`

Константа для установки/получения режима углового демпфирования тела. См. `BodyDampMode` для возможных значений. Значение этого параметра по умолчанию — `BODY_DAMP_MODE_COMBINE`.

<a id="entry-3e467a2b6e996b"></a>

### `BODY_PARAM_LINEAR_DAMP`

Значение `8` · Перечисление `BodyParameter`

Константа для установки/получения линейного коэффициента затухания тела. Значение этого параметра по умолчанию `0.0`.

<a id="entry-e88fca58a4e671"></a>

### `BODY_PARAM_ANGULAR_DAMP`

Значение `9` · Перечисление `BodyParameter`

Константа для установки/получения углового коэффициента демпфирования тела. Значение этого параметра по умолчанию `0.0`.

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

<a id="entry-4637066ccfd2c2"></a>

### `JOINT_TYPE_PIN`

Значение `0` · Перечисление `JointType`

Константа для создания штифтовых соединений.

<a id="entry-43e8ae7b3d2ebb"></a>

### `JOINT_TYPE_GROOVE`

Значение `1` · Перечисление `JointType`

Константа для создания пазов.

<a id="entry-c99ba198ada6e0"></a>

### `JOINT_TYPE_DAMPED_SPRING`

Значение `2` · Перечисление `JointType`

Константа для создания демпфирующих пружинных соединений.

<a id="entry-e297d6ff3f4b48"></a>

### `JOINT_TYPE_MAX`

Значение `3` · Перечисление `JointType`

Представляет размер перечисления `JointType`.

<a id="entry-e03b052c5e2d51"></a>

### `JOINT_PARAM_BIAS`

Значение `0` · Перечисление `JointParam`

Константа для установки/получения того, насколько быстро сочленение тянет тела назад, чтобы удовлетворить ограничение сочленения. Чем ниже значение, тем больше два тела могут тянуть сочленение. Значение этого параметра по умолчанию — `0.0`.
**Примечание:** В физике Godot этот параметр используется только для штифтовых и пазовых соединений.

<a id="entry-949f1a2c2319d8"></a>

### `JOINT_PARAM_MAX_BIAS`

Значение `1` · Перечисление `JointParam`

Константа для установки/получения максимальной скорости, с которой сочленение может применять исправления. Значение этого параметра по умолчанию — `3.40282e+38`.
**Примечание:** В физике Godot этот параметр используется только для сочленений с канавками.

<a id="entry-05913e94217a52"></a>

### `JOINT_PARAM_MAX_FORCE`

Значение `2` · Перечисление `JointParam`

Константа для установки/получения максимальной силы, которую может использовать соединение для воздействия на два тела. Значение этого параметра по умолчанию — `3.40282e+38`.
**Примечание:** В физике Годо этот параметр используется только для пазов.

<a id="entry-e0555871b9e04b"></a>

### `PIN_JOINT_SOFTNESS`

Значение `0` · Перечисление `PinJointParam`

Константа для установки/получения того, насколько может изгибаться соединение штифтового соединения. Значение этого параметра по умолчанию — `0.0`.

<a id="entry-b2cd75d2d5a62d"></a>

### `PIN_JOINT_LIMIT_UPPER`

Значение `1` · Перечисление `PinJointParam`

Максимальное вращение вокруг штифта.

<a id="entry-687a06ae6b475c"></a>

### `PIN_JOINT_LIMIT_LOWER`

Значение `2` · Перечисление `PinJointParam`

Минимальное вращение вокруг штифта.

<a id="entry-febe3b791b4b5b"></a>

### `PIN_JOINT_MOTOR_TARGET_VELOCITY`

Значение `3` · Перечисление `PinJointParam`

Целевая скорость двигателя. В радианах в секунду.

<a id="entry-330d42ae20779a"></a>

### `PIN_JOINT_FLAG_ANGULAR_LIMIT_ENABLED`

Значение `0` · Перечисление `PinJointFlag`

Если `true`, штифт имеет максимальное и минимальное вращение.

<a id="entry-e5f4d13039694a"></a>

### `PIN_JOINT_FLAG_MOTOR_ENABLED`

Значение `1` · Перечисление `PinJointFlag`

Если `true`, двигатель поворачивает штифт.

<a id="entry-bd25039a59e606"></a>

### `DAMPED_SPRING_REST_LENGTH`

Значение `0` · Перечисление `DampedSpringParam`

Устанавливает длину покоя пружинного соединения. Соединение всегда будет пытаться вернуться на эту длину при раздвижении. Значение этого параметра по умолчанию — расстояние между точками крепления соединения.

<a id="entry-b89c50043dccc1"></a>

### `DAMPED_SPRING_STIFFNESS`

Значение `1` · Перечисление `DampedSpringParam`

Устанавливает жесткость пружинного соединения. Соединение прикладывает силу, равную жесткости, умноженной на расстояние от его длины покоя. Значение этого параметра по умолчанию — `20.0`.

<a id="entry-cf9a8378810c4c"></a>

### `DAMPED_SPRING_DAMPING`

Значение `2` · Перечисление `DampedSpringParam`

Устанавливает коэффициент демпфирования пружинного соединения. Значение 0 указывает на недемпфированную пружину, а значение 1 заставляет систему достигать равновесия как можно быстрее (критическое демпфирование). Значение этого параметра по умолчанию — `1.5`.

<a id="entry-002b55411e96a3"></a>

### `CCD_MODE_DISABLED`

Значение `0` · Перечисление `CCDMode`

Отключает непрерывное обнаружение столкновений. Это самый быстрый способ обнаружения столкновений тел, но он может пропустить небольшие и/или быстро движущиеся объекты.

<a id="entry-4eb361a9c1d6b0"></a>

### `CCD_MODE_CAST_RAY`

Значение `1` · Перечисление `CCDMode`

Позволяет непрерывно обнаруживать столкновения с помощью raycasting. Это быстрее, чем shapecasting, но менее точно.

<a id="entry-83523edd624242"></a>

### `CCD_MODE_CAST_SHAPE`

Значение `2` · Перечисление `CCDMode`

Позволяет непрерывно обнаруживать столкновения с помощью шейпкастинга. Это самый медленный метод ПЗС, но и самый точный.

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

## Реализация в исходниках

- [servers/physics_2d/physics_server_2d.compat.inc](../source/servers/3a7d5a7a5d30d8.html)
- [servers/physics_2d/physics_server_2d.cpp](../source/servers/4bda34a7f5e967.html)
- [servers/physics_2d/physics_server_2d.h](../source/servers/35b74a9e86562b.html)
