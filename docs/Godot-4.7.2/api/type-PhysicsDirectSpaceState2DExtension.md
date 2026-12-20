# PhysicsDirectSpaceState2DExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PhysicsDirectSpaceState2D](type-PhysicsDirectSpaceState2D.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsDirectSpaceState2DExtension.xml)

Предоставляет виртуальные методы, которые можно переопределить для создания пользовательских реализаций [PhysicsDirectSpaceState2D](type-PhysicsDirectSpaceState2D.md).

Этот класс расширяет [PhysicsDirectSpaceState2D](type-PhysicsDirectSpaceState2D.md), предоставляя дополнительные виртуальные методы, которые можно переопределить. Когда эти методы переопределяются, они будут вызываться вместо внутренних методов физического сервера.
Предназначено для использования с GDExtension для создания пользовательских реализаций [PhysicsDirectSpaceState2D](type-PhysicsDirectSpaceState2D.md).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-adaa8a2a2fea6b"></a>

### `_cast_motion(shape_rid: RID, transform: Transform2D, motion: Vector2, margin: float, collision_mask: int, collide_with_bodies: bool, collide_with_areas: bool, r_closest_safe: float*, r_closest_unsafe: float*) → bool`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectSpaceState2D.cast_motion`. Контракт базового метода приведён ниже.

Проверяет, насколько далеко [Shape2D](type-Shape2D.md) может двигаться без столкновений. Все параметры для запроса, включая форму и движение, предоставляются через объект [PhysicsShapeQueryParameters2D](type-PhysicsShapeQueryParameters2D.md).
Возвращает массив с безопасными и небезопасными пропорциями (от 0 до 1) движения. Безопасная пропорция — это максимальная часть движения, которую можно выполнить без столкновений. Небезопасная пропорция — это минимальная часть расстояния, которое необходимо пройти для столкновения. Если столкновение не обнаружено, будет возвращен результат `[1.0, 1.0]`.
**Примечание:** Любые [Shape2D](type-Shape2D.md), с которыми фигура уже сталкивается, например, внутри, будут игнорироваться. Используйте `collide_shape`, чтобы определить [Shape2D](type-Shape2D.md), с которыми фигура уже сталкивается.

<a id="entry-e237dd3f715df4"></a>

### `_collide_shape(shape_rid: RID, transform: Transform2D, motion: Vector2, margin: float, collision_mask: int, collide_with_bodies: bool, collide_with_areas: bool, r_results: void*, max_results: int, r_result_count: int32_t*) → bool`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectSpaceState2D.collide_shape`. Контракт базового метода приведён ниже.

Проверяет пересечения формы, заданной через объект [PhysicsShapeQueryParameters2D](type-PhysicsShapeQueryParameters2D.md), с пространством. Результирующий массив содержит список точек, где форма пересекает другую. Как и в случае с `intersect_shape`, количество возвращаемых результатов может быть ограничено для экономии времени обработки.
Возвращаемые точки представляют собой список пар точек контакта. Для каждой пары первая находится в форме, переданной в объект [PhysicsShapeQueryParameters2D](type-PhysicsShapeQueryParameters2D.md), вторая находится в столкновенной форме из физического пространства.

<a id="entry-7e9a8d33634dff"></a>

### `_intersect_point(position: Vector2, canvas_instance_id: int, collision_mask: int, collide_with_bodies: bool, collide_with_areas: bool, r_results: PhysicsServer2DExtensionShapeResult*, max_results: int) → int`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectSpaceState2D.intersect_point`. Контракт базового метода приведён ниже.

Проверяет, находится ли точка внутри какой-либо сплошной фигуры. Положение и другие параметры определяются через [PhysicsPointQueryParameters2D](type-PhysicsPointQueryParameters2D.md). Фигуры, внутри которых находится точка, возвращаются в массиве, содержащем словари со следующими полями:
`collider`: сталкивающийся объект.
`collider_id`: идентификатор сталкивающегося объекта.
`rid`: [RID](type-RID.md) пересекающегося объекта.
`shape`: индекс формы сталкивающейся фигуры.
Количество пересечений можно ограничить с помощью параметра `max_results`, чтобы сократить время обработки.
**Примечание:** [ConcavePolygonShape2D](type-ConcavePolygonShape2D.md) и [CollisionPolygon2D](type-CollisionPolygon2D.md) в режиме построения `Segments` не являются сплошными фигурами. Поэтому они не будут обнаружены.

<a id="entry-82796f6a5bbbd6"></a>

### `_intersect_ray(from: Vector2, to: Vector2, collision_mask: int, collide_with_bodies: bool, collide_with_areas: bool, hit_from_inside: bool, r_result: PhysicsServer2DExtensionRayResult*) → bool`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectSpaceState2D.intersect_ray`. Контракт базового метода приведён ниже.

Пересекает луч в заданном пространстве. Положение луча и другие параметры определяются через [PhysicsRayQueryParameters2D](type-PhysicsRayQueryParameters2D.md). Возвращаемый объект представляет собой словарь со следующими полями:
`collider`: сталкивающийся объект.
`collider_id`: идентификатор сталкивающегося объекта.
`normal`: нормаль поверхности объекта в точке пересечения или `Vector2(0, 0)`, если луч начинается внутри фигуры и `PhysicsRayQueryParameters2D.hit_from_inside` равен `true`.
`position`: точка пересечения.
`rid`: [RID](type-RID.md) пересекающегося объекта.
`shape`: индекс фигуры сталкивающейся фигуры.
Если луч ничего не пересек, то возвращается пустой словарь.

<a id="entry-786247f9964cf3"></a>

### `_intersect_shape(shape_rid: RID, transform: Transform2D, motion: Vector2, margin: float, collision_mask: int, collide_with_bodies: bool, collide_with_areas: bool, r_result: PhysicsServer2DExtensionShapeResult*, max_results: int) → int`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectSpaceState2D.intersect_shape`. Контракт базового метода приведён ниже.

Проверяет пересечения формы, заданной через объект [PhysicsShapeQueryParameters2D](type-PhysicsShapeQueryParameters2D.md), с пространством. Пересеченные формы возвращаются в массиве, содержащем словари со следующими полями:
`collider`: сталкивающийся объект.
`collider_id`: идентификатор сталкивающегося объекта.
`rid`: [RID](type-RID.md) пересекающегося объекта.
`shape`: индекс формы сталкивающейся формы.
Количество пересечений можно ограничить параметром `max_results`, чтобы сократить время обработки.

<a id="entry-4e2990c264754c"></a>

### `_rest_info(shape_rid: RID, transform: Transform2D, motion: Vector2, margin: float, collision_mask: int, collide_with_bodies: bool, collide_with_areas: bool, r_rest_info: PhysicsServer2DExtensionShapeRestInfo*) → bool`

Модификаторы `virtual required`

Точка входа реализации PhysicsDirectSpaceState2DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-89ef5267a80c42"></a>

### `is_body_excluded_from_query(body: RID) → bool`

[physics_server_2d_extension.cpp, строка 35](../source/servers/a3395704f0c81a.html#f0)

Модификаторы `const`

Проверяет, входит ли RID тела в список исключений текущего запроса пространства.

## Реализация в исходниках

- [servers/physics_2d/physics_server_2d_extension.cpp](../source/servers/a3395704f0c81a.html)
- [servers/physics_2d/physics_server_2d_extension.h](../source/servers/56d851b70b7ea5.html)
