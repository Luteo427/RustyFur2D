# PhysicsDirectSpaceState2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsDirectSpaceState2D.xml)

Предоставляет прямой доступ к физическому пространству в [PhysicsServer2D](type-PhysicsServer2D.md).

Предоставляет прямой доступ к физическому пространству в [PhysicsServer2D](type-PhysicsServer2D.md). Используется в основном для выполнения запросов к объектам и областям, находящимся в заданном пространстве.
**Примечание:** Этот класс не предназначен для непосредственного создания экземпляра. Используйте `World2D.direct_space_state`, чтобы получить состояние физического 2D-пространства мира.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)
- [Ray-casting](../manual/tutorials/physics/ray-casting.html)

## Методы

<a id="entry-a3681b4701bfa0"></a>

### `cast_motion(parameters: PhysicsShapeQueryParameters2D) → PackedFloat32Array`

Проверяет, насколько далеко [Shape2D](type-Shape2D.md) может двигаться без столкновений. Все параметры для запроса, включая форму и движение, предоставляются через объект [PhysicsShapeQueryParameters2D](type-PhysicsShapeQueryParameters2D.md).
Возвращает массив с безопасными и небезопасными пропорциями (от 0 до 1) движения. Безопасная пропорция — это максимальная часть движения, которую можно выполнить без столкновений. Небезопасная пропорция — это минимальная часть расстояния, которое необходимо пройти для столкновения. Если столкновение не обнаружено, будет возвращен результат `[1.0, 1.0]`.
**Примечание:** Любые [Shape2D](type-Shape2D.md), с которыми фигура уже сталкивается, например, внутри, будут игнорироваться. Используйте `collide_shape`, чтобы определить [Shape2D](type-Shape2D.md), с которыми фигура уже сталкивается.

<a id="entry-f77044a31de852"></a>

### `collide_shape(parameters: PhysicsShapeQueryParameters2D, max_results: int = 32) → Vector2[]`

Проверяет пересечения формы, заданной через объект [PhysicsShapeQueryParameters2D](type-PhysicsShapeQueryParameters2D.md), с пространством. Результирующий массив содержит список точек, где форма пересекает другую. Как и в случае с `intersect_shape`, количество возвращаемых результатов может быть ограничено для экономии времени обработки.
Возвращаемые точки представляют собой список пар точек контакта. Для каждой пары первая находится в форме, переданной в объект [PhysicsShapeQueryParameters2D](type-PhysicsShapeQueryParameters2D.md), вторая находится в столкновенной форме из физического пространства.

<a id="entry-2df2e9f1fe2174"></a>

### `get_rest_info(parameters: PhysicsShapeQueryParameters2D) → Dictionary`

Проверяет пересечения фигуры, заданной через объект [PhysicsShapeQueryParameters2D](type-PhysicsShapeQueryParameters2D.md), с пространством. Если она сталкивается с несколькими фигурами, выбирается ближайшая. Возвращаемый объект представляет собой словарь, содержащий следующие поля:
`collider_id`: идентификатор сталкивающегося объекта.
`linear_velocity`: скорость сталкивающегося объекта [Vector2](type-Vector2.md). Если объект является [Area2D](type-Area2D.md), результатом будет `(0, 0)`.
`normal`: нормаль столкновения фигуры запроса в точке пересечения, направленная от пересекающегося объекта.
`point`: точка пересечения.
`rid`: [RID](type-RID.md) пересекающегося объекта.
`shape`: индекс фигуры сталкивающейся фигуры.
Если фигура ничего не пересекает, то возвращается пустой словарь.

<a id="entry-0b72f23816c77b"></a>

### `intersect_point(parameters: PhysicsPointQueryParameters2D, max_results: int = 32) → Dictionary[]`

Проверяет, находится ли точка внутри какой-либо сплошной фигуры. Положение и другие параметры определяются через [PhysicsPointQueryParameters2D](type-PhysicsPointQueryParameters2D.md). Фигуры, внутри которых находится точка, возвращаются в массиве, содержащем словари со следующими полями:
`collider`: сталкивающийся объект.
`collider_id`: идентификатор сталкивающегося объекта.
`rid`: [RID](type-RID.md) пересекающегося объекта.
`shape`: индекс формы сталкивающейся фигуры.
Количество пересечений можно ограничить с помощью параметра `max_results`, чтобы сократить время обработки.
**Примечание:** [ConcavePolygonShape2D](type-ConcavePolygonShape2D.md) и [CollisionPolygon2D](type-CollisionPolygon2D.md) в режиме построения `Segments` не являются сплошными фигурами. Поэтому они не будут обнаружены.

<a id="entry-730a072920d55c"></a>

### `intersect_ray(parameters: PhysicsRayQueryParameters2D) → Dictionary`

Пересекает луч в заданном пространстве. Положение луча и другие параметры определяются через [PhysicsRayQueryParameters2D](type-PhysicsRayQueryParameters2D.md). Возвращаемый объект представляет собой словарь со следующими полями:
`collider`: сталкивающийся объект.
`collider_id`: идентификатор сталкивающегося объекта.
`normal`: нормаль поверхности объекта в точке пересечения или `Vector2(0, 0)`, если луч начинается внутри фигуры и `PhysicsRayQueryParameters2D.hit_from_inside` равен `true`.
`position`: точка пересечения.
`rid`: [RID](type-RID.md) пересекающегося объекта.
`shape`: индекс фигуры сталкивающейся фигуры.
Если луч ничего не пересек, то возвращается пустой словарь.

<a id="entry-bad9a45631f4d8"></a>

### `intersect_shape(parameters: PhysicsShapeQueryParameters2D, max_results: int = 32) → Dictionary[]`

Проверяет пересечения формы, заданной через объект [PhysicsShapeQueryParameters2D](type-PhysicsShapeQueryParameters2D.md), с пространством. Пересеченные формы возвращаются в массиве, содержащем словари со следующими полями:
`collider`: сталкивающийся объект.
`collider_id`: идентификатор сталкивающегося объекта.
`rid`: [RID](type-RID.md) пересекающегося объекта.
`shape`: индекс формы сталкивающейся формы.
Количество пересечений можно ограничить параметром `max_results`, чтобы сократить время обработки.

## Реализация в исходниках

- [servers/physics_2d/physics_server_2d.cpp](../source/servers/4bda34a7f5e967.html)
