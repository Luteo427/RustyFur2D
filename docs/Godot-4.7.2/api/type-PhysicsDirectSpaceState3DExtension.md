# PhysicsDirectSpaceState3DExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PhysicsDirectSpaceState3D](type-PhysicsDirectSpaceState3D.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsDirectSpaceState3DExtension.xml)

Предоставляет виртуальные методы, которые можно переопределить для создания пользовательских реализаций [PhysicsDirectSpaceState3D](type-PhysicsDirectSpaceState3D.md).

Этот класс расширяет [PhysicsDirectSpaceState3D](type-PhysicsDirectSpaceState3D.md), предоставляя дополнительные виртуальные методы, которые можно переопределить. Когда эти методы переопределяются, они будут вызываться вместо внутренних методов физического сервера.
Предназначено для использования с GDExtension для создания пользовательских реализаций [PhysicsDirectSpaceState3D](type-PhysicsDirectSpaceState3D.md).

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-2a12d2149c05f1"></a>

### `_cast_motion(shape_rid: RID, transform: Transform3D, motion: Vector3, margin: float, collision_mask: int, collide_with_bodies: bool, collide_with_areas: bool, r_closest_safe: float*, r_closest_unsafe: float*, r_info: PhysicsServer3DExtensionShapeRestInfo*) → bool`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectSpaceState3D.cast_motion`. Контракт базового метода приведён ниже.

Проверяет, насколько далеко [Shape3D](type-Shape3D.md) может двигаться без столкновений. Все параметры для запроса, включая форму и движение, предоставляются через объект [PhysicsShapeQueryParameters3D](type-PhysicsShapeQueryParameters3D.md).
Возвращает массив с безопасными и небезопасными пропорциями (от 0 до 1) движения. Безопасная пропорция — это максимальная часть движения, которую можно выполнить без столкновений. Небезопасная пропорция — это минимальная часть расстояния, которое необходимо пройти для столкновения. Если столкновение не обнаружено, будет возвращен результат `[1.0, 1.0]`.
**Примечание:** Любые [Shape3D](type-Shape3D.md), с которыми фигура уже сталкивается, например, внутри, будут игнорироваться. Используйте `collide_shape`, чтобы определить [Shape3D](type-Shape3D.md), с которыми фигура уже сталкивается.

<a id="entry-8e27f81db52180"></a>

### `_collide_shape(shape_rid: RID, transform: Transform3D, motion: Vector3, margin: float, collision_mask: int, collide_with_bodies: bool, collide_with_areas: bool, r_results: void*, max_results: int, r_result_count: int32_t*) → bool`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectSpaceState3D.collide_shape`. Контракт базового метода приведён ниже.

Проверяет пересечения формы, заданной через объект [PhysicsShapeQueryParameters3D](type-PhysicsShapeQueryParameters3D.md), с пространством. Результирующий массив содержит список точек, в которых форма пересекает другую. Как и в случае с `intersect_shape`, количество возвращаемых результатов может быть ограничено для экономии времени обработки.
Возвращаемые точки представляют собой список пар точек контакта. Для каждой пары первая находится в форме, переданной в объект [PhysicsShapeQueryParameters3D](type-PhysicsShapeQueryParameters3D.md), вторая — в столкновенной форме из физического пространства.
**Примечание:** Этот метод не учитывает свойство `motion` объекта.

<a id="entry-292b4a22fad84d"></a>

### `_get_closest_point_to_object_volume(object: RID, point: Vector3) → Vector3`

Модификаторы `virtual required const`

Точка входа реализации PhysicsDirectSpaceState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-771ecdaa717892"></a>

### `_intersect_point(position: Vector3, collision_mask: int, collide_with_bodies: bool, collide_with_areas: bool, r_results: PhysicsServer3DExtensionShapeResult*, max_results: int) → int`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectSpaceState3D.intersect_point`. Контракт базового метода приведён ниже.

Проверяет, находится ли точка внутри какой-либо сплошной фигуры. Положение и другие параметры определяются через [PhysicsPointQueryParameters3D](type-PhysicsPointQueryParameters3D.md). Фигуры, внутри которых находится точка, возвращаются в массиве, содержащем словари со следующими полями:
`collider`: сталкивающийся объект.
`collider_id`: идентификатор сталкивающегося объекта.
`rid`: [RID](type-RID.md) пересекающегося объекта.
`shape`: индекс сталкивающейся фигуры.
Количество пересечений можно ограничить параметром `max_results`, чтобы сократить время обработки.

<a id="entry-35803581dc57bb"></a>

### `_intersect_ray(from: Vector3, to: Vector3, collision_mask: int, collide_with_bodies: bool, collide_with_areas: bool, hit_from_inside: bool, hit_back_faces: bool, pick_ray: bool, r_result: PhysicsServer3DExtensionRayResult*) → bool`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectSpaceState3D.intersect_ray`. Контракт базового метода приведён ниже.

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

<a id="entry-c5ffe392793f1f"></a>

### `_intersect_shape(shape_rid: RID, transform: Transform3D, motion: Vector3, margin: float, collision_mask: int, collide_with_bodies: bool, collide_with_areas: bool, r_result_count: PhysicsServer3DExtensionShapeResult*, max_results: int) → int`

Модификаторы `virtual required`

Обработчик операции `PhysicsDirectSpaceState3D.intersect_shape`. Контракт базового метода приведён ниже.

Проверяет пересечения формы, заданной через объект [PhysicsShapeQueryParameters3D](type-PhysicsShapeQueryParameters3D.md), с пространством. Пересеченные формы возвращаются в массиве, содержащем словари со следующими полями:
`collider`: сталкивающийся объект.
`collider_id`: идентификатор сталкивающегося объекта.
`rid`: [RID](type-RID.md) пересекающегося объекта.
`shape`: индекс формы сталкивающейся формы.
Количество пересечений можно ограничить параметром `max_results`, чтобы сократить время обработки.
**Примечание:** Этот метод не учитывает свойство `motion` объекта.

<a id="entry-8f08f3eb6845af"></a>

### `_rest_info(shape_rid: RID, transform: Transform3D, motion: Vector3, margin: float, collision_mask: int, collide_with_bodies: bool, collide_with_areas: bool, r_rest_info: PhysicsServer3DExtensionShapeRestInfo*) → bool`

Модификаторы `virtual required`

Точка входа реализации PhysicsDirectSpaceState3DExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-89ef5267a80c42"></a>

### `is_body_excluded_from_query(body: RID) → bool`

[physics_server_3d_extension.cpp, строка 35](../source/servers/40e70433bb0a80.html#f0)

Модификаторы `const`

Проверяет, входит ли RID тела в список исключений текущего запроса пространства.

## Реализация в исходниках

- [servers/physics_3d/physics_server_3d_extension.cpp](../source/servers/40e70433bb0a80.html)
- [servers/physics_3d/physics_server_3d_extension.h](../source/servers/1dc5e8175fd9d3.html)
