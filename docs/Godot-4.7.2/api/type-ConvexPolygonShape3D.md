# ConvexPolygonShape3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shape3D](type-Shape3D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ConvexPolygonShape3D.xml)

Трехмерная выпуклая многогранная форма, используемая для физического столкновения.

Трехмерная выпуклая многогранная форма, предназначенная для использования в физике. Обычно используется для предоставления формы для [CollisionShape3D](type-CollisionShape3D.md).
[ConvexPolygonShape3D](type-ConvexPolygonShape3D.md) является *сплошным*, что означает, что он обнаруживает столкновения от объектов, которые полностью находятся внутри него, в отличие от [ConcavePolygonShape3D](type-ConcavePolygonShape3D.md), который является полым. Это делает его более подходящим как для обнаружения, так и для физики.
**Выпуклая декомпозиция:** Вогнутый многогранник можно разбить на несколько выпуклых многогранников. Это позволяет динамическим физическим телам иметь сложные вогнутые столкновения (за счет производительности) и может быть достигнуто с помощью нескольких узлов [ConvexPolygonShape3D](type-ConvexPolygonShape3D.md). Чтобы сгенерировать выпуклую декомпозицию из сетки, выберите узел [MeshInstance3D](type-MeshInstance3D.md), перейдите в меню **Mesh**, которое появляется над областью просмотра, и выберите **Create Multiple Convex Collision Siblings**. В качестве альтернативы, `MeshInstance3D.create_multiple_convex_collisions` можно вызвать в скрипте для выполнения этой декомпозиции во время выполнения.
**Производительность:** [ConvexPolygonShape3D](type-ConvexPolygonShape3D.md) быстрее проверяет столкновения по сравнению с [ConcavePolygonShape3D](type-ConcavePolygonShape3D.md), но медленнее, чем примитивные формы столкновений, такие как [SphereShape3D](type-SphereShape3D.md) и [BoxShape3D](type-BoxShape3D.md). Его использование, как правило, должно быть ограничено объектами среднего размера, столкновения которых не могут быть точно представлены примитивными формами.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [3D Physics Tests Demo](https://godotengine.org/asset-library/asset/2747)

## Свойства

<a id="entry-e394d233cbc828"></a>

### `points`

Тип `PackedVector3Array` · Запись `set_points` · Чтение `get_points` · По умолчанию `PackedVector3Array()`

Список 3D точек, образующих выпуклую многоугольную форму.

## Дополнительные методы в дампе Windows

<a id="entry-72275a2531d80f"></a>

### `set_points(points: PackedVector3Array) → void`

[convex_polygon_shape_3d.cpp, строка 112](../source/scene/ff6db77adf4a2d.html#f4)

Записывает значение свойства `points`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b73a2e3926e720"></a>

### `get_points() → PackedVector3Array`

[convex_polygon_shape_3d.cpp, строка 118](../source/scene/ff6db77adf4a2d.html#f5)

Возвращает значение свойства `points`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/convex_polygon_shape_3d.cpp](../source/scene/ff6db77adf4a2d.html)
