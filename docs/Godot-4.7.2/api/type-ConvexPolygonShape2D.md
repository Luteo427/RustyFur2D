# ConvexPolygonShape2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shape2D](type-Shape2D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ConvexPolygonShape2D.xml)

Выпуклая двухмерная многоугольная форма, используемая для физического столкновения.

Форма 2D выпуклого многоугольника, предназначенная для использования в физике. Используется внутри в [CollisionPolygon2D](type-CollisionPolygon2D.md), когда он находится в режиме `CollisionPolygon2D.BUILD_SOLIDS`.
[ConvexPolygonShape2D](type-ConvexPolygonShape2D.md) является *твердым*, что означает, что он обнаруживает столкновения от объектов, которые полностью находятся внутри него, в отличие от [ConcavePolygonShape2D](type-ConcavePolygonShape2D.md), который является полым. Это делает его более подходящим как для обнаружения, так и для физики.
**Выпуклая декомпозиция:** Вогнутый полигон может быть разделен на несколько выпуклых полигонов. Это позволяет динамическим физическим телам иметь сложные вогнутые столкновения (за счет производительности) и может быть достигнуто с помощью нескольких узлов [ConvexPolygonShape2D](type-ConvexPolygonShape2D.md) или с помощью узла [CollisionPolygon2D](type-CollisionPolygon2D.md) в режиме `CollisionPolygon2D.BUILD_SOLIDS`. Чтобы сгенерировать полигон столкновения из спрайта, выберите узел [Sprite2D](type-Sprite2D.md), перейдите в меню **Sprite2D**, которое появляется над областью просмотра, и выберите **Создать Polygon2D Sibling**.
**Производительность:** [ConvexPolygonShape2D](type-ConvexPolygonShape2D.md) быстрее проверяет столкновения по сравнению с [ConcavePolygonShape2D](type-ConcavePolygonShape2D.md), но медленнее, чем примитивные формы столкновений, такие как [CircleShape2D](type-CircleShape2D.md) и [RectangleShape2D](type-RectangleShape2D.md). Его использование, как правило, должно быть ограничено объектами среднего размера, столкновения которых не могут быть точно представлены примитивными формами.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-c43f505d31add6"></a>

### `set_point_cloud(point_cloud: PackedVector2Array) → void`

[convex_polygon_shape_2d.cpp, строка 81](../source/scene/54ea3cbdb09bea.html#f4)

На основе предоставленного набора точек это назначает свойство `points` с использованием алгоритма выпуклой оболочки, удаляя все ненужные точки. Подробности см. в `Geometry2D.convex_hull`.

## Свойства

<a id="entry-e394d233cbc828"></a>

### `points`

Тип `PackedVector2Array` · Запись `set_points` · Чтение `get_points` · По умолчанию `PackedVector2Array()`

Список вершин многоугольника, образующих выпуклую оболочку. Может быть в порядке по часовой стрелке или против часовой стрелки.
**Предупреждение:** Устанавливайте это свойство только для списка точек, которые фактически образуют выпуклую оболочку. Используйте `set_point_cloud` для генерации выпуклой оболочки произвольного набора точек.

## Дополнительные методы в дампе Windows

<a id="entry-3af88e8b4bde0b"></a>

### `set_points(points: PackedVector2Array) → void`

[convex_polygon_shape_2d.cpp, строка 87](../source/scene/54ea3cbdb09bea.html#f5)

Записывает значение свойства `points`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eca6c915353760"></a>

### `get_points() → PackedVector2Array`

[convex_polygon_shape_2d.cpp, строка 93](../source/scene/54ea3cbdb09bea.html#f6)

Возвращает значение свойства `points`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/convex_polygon_shape_2d.cpp](../source/scene/54ea3cbdb09bea.html)
