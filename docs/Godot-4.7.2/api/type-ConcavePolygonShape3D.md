# ConcavePolygonShape3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shape3D](type-Shape3D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ConcavePolygonShape3D.xml)

Трехмерная сетка, используемая для физики столкновений.

Трехмерная тримеш-форма, предназначенная для использования в физике. Обычно используется для предоставления формы для [CollisionShape3D](type-CollisionShape3D.md).
Будучи просто набором взаимосвязанных треугольников, [ConcavePolygonShape3D](type-ConcavePolygonShape3D.md) является наиболее свободно настраиваемой отдельной трехмерной формой. Ее можно использовать для формирования многогранников любой природы или даже форм, которые не охватывают объем. Однако [ConcavePolygonShape3D](type-ConcavePolygonShape3D.md) является *полой*, даже если взаимосвязанные треугольники охватывают объем, что часто делает ее непригодной для физики или обнаружения.
**Примечание:** При использовании для столкновений [ConcavePolygonShape3D](type-ConcavePolygonShape3D.md) предназначен для работы со статическими узлами [CollisionShape3D](type-CollisionShape3D.md), такими как [StaticBody3D](type-StaticBody3D.md), и, скорее всего, не будет хорошо себя вести для [CharacterBody3D](type-CharacterBody3D.md) или [RigidBody3D](type-RigidBody3D.md) в режиме, отличном от Static.
**Предупреждение:** Физические тела небольшого размера имеют шанс пройти сквозь эту форму при быстром движении. Это происходит, потому что в одном кадре физическое тело может находиться «снаружи» формы, а в следующем кадре — «внутри» нее. [ConcavePolygonShape3D](type-ConcavePolygonShape3D.md) — полый, поэтому он не обнаружит столкновение.
**Производительность:** Из-за своей сложности [ConcavePolygonShape3D](type-ConcavePolygonShape3D.md) является самой медленной 3D-формой столкновений для проверки столкновений. Ее использование, как правило, должно быть ограничено геометрией уровня. Для выпуклой геометрии следует использовать [ConvexPolygonShape3D](type-ConvexPolygonShape3D.md). Для динамических физических тел, которым требуется вогнутое столкновение, можно использовать несколько [ConvexPolygonShape3D](type-ConvexPolygonShape3D.md) для представления его столкновения с помощью выпуклого разложения; см. документацию [ConvexPolygonShape3D](type-ConvexPolygonShape3D.md) для получения инструкций.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [3D Physics Tests Demo](https://godotengine.org/asset-library/asset/2747)

## Методы

<a id="entry-99067a5562cc79"></a>

### `get_faces() → PackedVector3Array`

[concave_polygon_shape_3d.cpp, строка 106](../source/scene/cd816d822b20e1.html#f5)

Модификаторы `const`

Возвращает грани формы тримеша как массив вершин. Массив (длины, делящейся на три) естественным образом делится на тройки; каждая тройка вершин определяет треугольник.

<a id="entry-07e787c9bc383a"></a>

### `set_faces(faces: PackedVector3Array) → void`

[concave_polygon_shape_3d.cpp, строка 100](../source/scene/cd816d822b20e1.html#f4)

Устанавливает грани формы тримеша (trimesh) из массива вершин. Массив `faces` должен состоять из троек таким образом, чтобы каждая тройка вершин определяла треугольник.

## Свойства

<a id="entry-7e091159ddc135"></a>

### `backface_collision`

Тип `bool` · Запись `set_backface_collision_enabled` · Чтение `is_backface_collision_enabled` · По умолчанию `false`

Если установлено значение `true`, столкновения происходят по обе стороны граней вогнутой формы. В противном случае они происходят только вдоль нормалей граней.

## Дополнительные методы в дампе Windows

<a id="entry-b55a4192734aeb"></a>

### `set_backface_collision_enabled(enabled: bool) → void`

[concave_polygon_shape_3d.cpp, строка 110](../source/scene/cd816d822b20e1.html#f6)

Записывает значение свойства `backface_collision`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-49c2f850c7dab4"></a>

### `is_backface_collision_enabled() → bool`

[concave_polygon_shape_3d.cpp, строка 119](../source/scene/cd816d822b20e1.html#f7)

Возвращает значение свойства `backface_collision`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/concave_polygon_shape_3d.cpp](../source/scene/cd816d822b20e1.html)
