# PhysicsDirectSpaceState3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsDirectSpaceState3D.xml)

Предоставляет прямой доступ к физическому пространству в [PhysicsServer3D](type-PhysicsServer3D.md).

Предоставляет прямой доступ к физическому пространству в [PhysicsServer3D](type-PhysicsServer3D.md). Используется в основном для выполнения запросов к объектам и областям, находящимся в заданном пространстве.
**Примечание:** Этот класс не предназначен для непосредственного создания экземпляра. Используйте `World3D.direct_space_state`, чтобы получить состояние физического трехмерного пространства мира.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)
- [Ray-casting](../manual/tutorials/physics/ray-casting.html)

## Методы

<a id="entry-f9c5be38f8dd52"></a>

### `cast_motion(parameters: PhysicsShapeQueryParameters3D) → PackedFloat32Array`

Проверяет, насколько далеко [Shape3D](type-Shape3D.md) может двигаться без столкновений. Все параметры для запроса, включая форму и движение, предоставляются через объект [PhysicsShapeQueryParameters3D](type-PhysicsShapeQueryParameters3D.md).
Возвращает массив с безопасными и небезопасными пропорциями (от 0 до 1) движения. Безопасная пропорция — это максимальная часть движения, которую можно выполнить без столкновений. Небезопасная пропорция — это минимальная часть расстояния, которое необходимо пройти для столкновения. Если столкновение не обнаружено, будет возвращен результат `[1.0, 1.0]`.
**Примечание:** Любые [Shape3D](type-Shape3D.md), с которыми фигура уже сталкивается, например, внутри, будут игнорироваться. Используйте `collide_shape`, чтобы определить [Shape3D](type-Shape3D.md), с которыми фигура уже сталкивается.

<a id="entry-b3dce9fad6966d"></a>

### `collide_shape(parameters: PhysicsShapeQueryParameters3D, max_results: int = 32) → Vector3[]`

Проверяет пересечения формы, заданной через объект [PhysicsShapeQueryParameters3D](type-PhysicsShapeQueryParameters3D.md), с пространством. Результирующий массив содержит список точек, в которых форма пересекает другую. Как и в случае с `intersect_shape`, количество возвращаемых результатов может быть ограничено для экономии времени обработки.
Возвращаемые точки представляют собой список пар точек контакта. Для каждой пары первая находится в форме, переданной в объект [PhysicsShapeQueryParameters3D](type-PhysicsShapeQueryParameters3D.md), вторая — в столкновенной форме из физического пространства.
**Примечание:** Этот метод не учитывает свойство `motion` объекта.

<a id="entry-aaaff534ddd317"></a>

### `get_rest_info(parameters: PhysicsShapeQueryParameters3D) → Dictionary`

Проверяет пересечения фигуры, заданной через объект [PhysicsShapeQueryParameters3D](type-PhysicsShapeQueryParameters3D.md), с пространством. Если она сталкивается с несколькими фигурами, выбирается ближайшая. Возвращаемый объект представляет собой словарь, содержащий следующие поля:
`collider_id`: идентификатор сталкивающегося объекта.
`linear_velocity`: скорость сталкивающегося объекта [Vector3](type-Vector3.md). Если объект является [Area3D](type-Area3D.md), результатом будет `(0, 0, 0)`.
`normal`: нормаль столкновения фигуры запроса в точке пересечения, направленная от пересекающегося объекта.
`point`: точка пересечения.
`rid`: [RID](type-RID.md) пересекающегося объекта.
`shape`: индекс фигуры сталкивающейся фигуры.
Если фигура ничего не пересекла, то вместо этого возвращается пустой словарь.
**Примечание:** Этот метод не учитывает свойство `motion` объекта.

<a id="entry-2969ea80111dbd"></a>

### `intersect_point(parameters: PhysicsPointQueryParameters3D, max_results: int = 32) → Dictionary[]`

Проверяет, находится ли точка внутри какой-либо сплошной фигуры. Положение и другие параметры определяются через [PhysicsPointQueryParameters3D](type-PhysicsPointQueryParameters3D.md). Фигуры, внутри которых находится точка, возвращаются в массиве, содержащем словари со следующими полями:
`collider`: сталкивающийся объект.
`collider_id`: идентификатор сталкивающегося объекта.
`rid`: [RID](type-RID.md) пересекающегося объекта.
`shape`: индекс сталкивающейся фигуры.
Количество пересечений можно ограничить параметром `max_results`, чтобы сократить время обработки.

<a id="entry-f91b42d9014d91"></a>

### `intersect_ray(parameters: PhysicsRayQueryParameters3D) → Dictionary`

Пересекает луч в заданном пространстве. Положение луча и другие параметры определяются через [PhysicsRayQueryParameters3D](type-PhysicsRayQueryParameters3D.md). Возвращаемый объект представляет собой словарь со следующими полями:
`collider`: сталкивающийся объект.
`collider_id`: идентификатор сталкивающегося объекта.
`normal`: нормаль поверхности объекта в точке пересечения или `Vector3(0, 0, 0)`, если луч начинается внутри фигуры и `PhysicsRayQueryParameters3D.hit_from_inside` равен `true`.
`position`: точка пересечения.
`face_index`: индекс грани в точке пересечения.
**Примечание:** Возвращает допустимое число, только если пересекаемая фигура является [ConcavePolygonShape3D](type-ConcavePolygonShape3D.md). В противном случае возвращается `-1`.
`rid`: [RID](type-RID.md) пересекающегося объекта.
`shape`: Индекс формы сталкивающейся фигуры.
Если луч ничего не пересек, то вместо этого возвращается пустой словарь.

<a id="entry-df96fbf15a7fc5"></a>

### `intersect_shape(parameters: PhysicsShapeQueryParameters3D, max_results: int = 32) → Dictionary[]`

Проверяет пересечения формы, заданной через объект [PhysicsShapeQueryParameters3D](type-PhysicsShapeQueryParameters3D.md), с пространством. Пересеченные формы возвращаются в массиве, содержащем словари со следующими полями:
`collider`: сталкивающийся объект.
`collider_id`: идентификатор сталкивающегося объекта.
`rid`: [RID](type-RID.md) пересекающегося объекта.
`shape`: индекс формы сталкивающейся формы.
Количество пересечений можно ограничить параметром `max_results`, чтобы сократить время обработки.
**Примечание:** Этот метод не учитывает свойство `motion` объекта.

## Реализация в исходниках

- [servers/physics_3d/physics_server_3d.cpp](../source/servers/6bde356ac604ae.html)
