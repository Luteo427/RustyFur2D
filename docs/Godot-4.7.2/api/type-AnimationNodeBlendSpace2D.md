# AnimationNodeBlendSpace2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationRootNode](type-AnimationRootNode.md) → [AnimationNode](type-AnimationNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeBlendSpace2D.xml)

Набор [AnimationRootNode](type-AnimationRootNode.md), размещенных в 2D-координатах, плавно переходящих между тремя соседними. Используется [AnimationTree](type-AnimationTree.md).

Ресурс, используемый [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md).
[AnimationNodeBlendSpace2D](type-AnimationNodeBlendSpace2D.md) представляет собой виртуальное 2D-пространство, на котором размещены [AnimationRootNode](type-AnimationRootNode.md). Выводит линейное смешивание трех смежных анимаций с использованием веса [Vector2](type-Vector2.md). Смежный в этом контексте означает три [AnimationRootNode](type-AnimationRootNode.md), составляющие треугольник, содержащий текущее значение.
Вы можете добавить вершины в пространство смешивания с помощью `add_blend_point` и автоматически триангулировать его, установив `auto_triangles` на `true`. В противном случае используйте `add_triangle` и `remove_triangle` для триангуляции пространства смешивания вручную.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Методы

<a id="entry-591098c37e9f59"></a>

### `add_blend_point(node: AnimationRootNode, pos: Vector2, at_index: int = -1, name: StringName = &"") → void`

[animation_blend_space_2d.cpp, строка 67](../source/scene/bc3b4be046a9fb.html#f3)

Добавляет новую точку `name`, представляющую `node` в позиции, заданной `pos`. Вы можете вставить ее по определенному индексу, используя аргумент `at_index`. Если вы используете значение по умолчанию для `at_index`, точка будет вставлена в конец массива точек смешивания.
**Примечание:** Если имя не указано, в качестве ссылки используется безопасный индекс. В будущем пустые имена будут считаться устаревшими, поэтому рекомендуется явно указывать имя.

<a id="entry-ae83ccc687b9f5"></a>

### `add_triangle(x: int, y: int, z: int, at_index: int = -1) → void`

[animation_blend_space_2d.cpp, строка 266](../source/scene/bc3b4be046a9fb.html#f15)

Создает новый треугольник, используя три точки `x`, `y` и `z`. Треугольники могут перекрываться. Вы можете вставить треугольник в определенный индекс, используя аргумент `at_index`. Если вы используете значение по умолчанию для `at_index`, точка вставляется в конец массива точек смешивания.

<a id="entry-1bc562005b323d"></a>

### `find_blend_point_by_name(name: StringName) → int`

[animation_blend_space_2d.cpp, строка 156](../source/scene/bc3b4be046a9fb.html#f10)

Модификаторы `const`

Возвращает индекс точки смешения с заданным `name`. Возвращает `-1`, если точка смешения с таким именем не найдена.

<a id="entry-2969e76eecf3d4"></a>

### `get_blend_point_count() → int`

[animation_blend_space_2d.cpp, строка 201](../source/scene/bc3b4be046a9fb.html#f12)

Модификаторы `const`

Возвращает количество точек в пространстве смешивания.

<a id="entry-17eab1105c97de"></a>

### `get_blend_point_name(point: int) → StringName`

[animation_blend_space_2d.cpp, строка 150](../source/scene/bc3b4be046a9fb.html#f9)

Модификаторы `const`

Возвращает имя точки смешения по индексу `point`.

<a id="entry-7d968b68094afd"></a>

### `get_blend_point_node(point: int) → AnimationRootNode`

[animation_blend_space_2d.cpp, строка 133](../source/scene/bc3b4be046a9fb.html#f7)

Модификаторы `const`

Возвращает [AnimationRootNode](type-AnimationRootNode.md), на который ссылается точка с индексом `point`.

<a id="entry-22942470e4e28f"></a>

### `get_blend_point_position(point: int) → Vector2`

[animation_blend_space_2d.cpp, строка 128](../source/scene/bc3b4be046a9fb.html#f6)

Модификаторы `const`

Возвращает положение точки с индексом `point`.

<a id="entry-6758c82390dcb5"></a>

### `get_triangle_count() → int`

[animation_blend_space_2d.cpp, строка 313](../source/scene/bc3b4be046a9fb.html#f18)

Модификаторы `const`

Возвращает количество треугольников в пространстве смешивания.

<a id="entry-5e0bb004274b8b"></a>

### `get_triangle_point(triangle: int, point: int) → int`

[animation_blend_space_2d.cpp, строка 299](../source/scene/bc3b4be046a9fb.html#f16)

Возвращает положение точки с индексом `point` в треугольнике с индексом `triangle`.

<a id="entry-702b3d86aefaea"></a>

### `remove_blend_point(point: int) → void`

[animation_blend_space_2d.cpp, строка 165](../source/scene/bc3b4be046a9fb.html#f11)

Удаляет точку с индексом `point` из пространства смешивания.

<a id="entry-22ce054753ae64"></a>

### `remove_triangle(triangle: int) → void`

[animation_blend_space_2d.cpp, строка 307](../source/scene/bc3b4be046a9fb.html#f17)

Удаляет треугольник с индексом `triangle` из пространства смешивания.

<a id="entry-956a74fd9bd603"></a>

### `reorder_blend_point(from_index: int, to_index: int) → void`

[animation_blend_space_2d.cpp, строка 205](../source/scene/bc3b4be046a9fb.html#f13)

Меняет местами точки смешивания в индексах `from_index` и `to_index`, заменив их позиции и свойства.

<a id="entry-813595dfd80496"></a>

### `set_blend_point_name(point: int, name: StringName) → void`

[animation_blend_space_2d.cpp, строка 138](../source/scene/bc3b4be046a9fb.html#f8)

Задает имя точки смешивания по индексу `point`. Если имя конфликтует с существующей точкой, будет автоматически сгенерировано уникальное имя.

<a id="entry-ced14e4266f62b"></a>

### `set_blend_point_node(point: int, node: AnimationRootNode) → void`

[animation_blend_space_2d.cpp, строка 114](../source/scene/bc3b4be046a9fb.html#f5)

Изменяет [AnimationNode](type-AnimationNode.md), на который ссылается точка с индексом `point`.

<a id="entry-9510168b483c1e"></a>

### `set_blend_point_position(point: int, pos: Vector2) → void`

[animation_blend_space_2d.cpp, строка 108](../source/scene/bc3b4be046a9fb.html#f4)

Обновляет положение точки с индексом `point` в пространстве смешивания.

## Свойства

<a id="entry-9e12a595642945"></a>

### `auto_triangles`

Тип `bool` · Запись `set_auto_triangles` · Чтение `get_auto_triangles` · По умолчанию `true`

Если `true`, пространство смешивания триангулируется автоматически. Сетка обновляется каждый раз, когда вы добавляете или удаляете точки с помощью `add_blend_point` и `remove_blend_point`.

<a id="entry-7790a1e76886df"></a>

### `blend_mode`

Тип `int` · Запись `set_blend_mode` · Чтение `get_blend_mode` · Перечисление `AnimationNodeBlendSpace2D.BlendMode` · По умолчанию `0`

Управляет интерполяцией между анимациями.

<a id="entry-b4e0153d7a2950"></a>

### `cyclic_length`

Тип `float` · Запись `set_cyclic_length` · Чтение `get_cyclic_length` · По умолчанию `0.0`

Длительность цикла в секундах, используемая `SYNC_MODE_CYCLIC_CONSTANT`. Все анимации масштабируются по времени таким образом, чтобы за этот период они завершили один полный цикл. Для применения циклической синхронизации значение должно быть больше `0`.

<a id="entry-befb561e735c8e"></a>

### `max_space`

Тип `Vector2` · Запись `set_max_space` · Чтение `get_max_space` · По умолчанию `Vector2(1, 1)`

Верхний предел осей X и Y пространства смешивания для положения точек. См. `add_blend_point`.

<a id="entry-c1103294523870"></a>

### `min_space`

Тип `Vector2` · Запись `set_min_space` · Чтение `get_min_space` · По умолчанию `Vector2(-1, -1)`

Нижний предел осей X и Y пространства смешивания для положения точек. См. `add_blend_point`.

<a id="entry-74f41318e1a395"></a>

### `snap`

Тип `Vector2` · Запись `set_snap` · Чтение `get_snap` · По умолчанию `Vector2(0.1, 0.1)`

Приращение позиции для привязки при перемещении точки.

<a id="entry-340237c58fd01d"></a>

### `sync`

Тип `bool` · Запись `set_use_sync` · Чтение `is_using_sync`

Если `true`, режим синхронизации включен (эквивалентно `SYNC_MODE_INDEPENDENT`). Это свойство сохранено для обратной совместимости.

**deprecated** Вместо этого используйте `sync_mode`.

<a id="entry-888ed899ecf1c7"></a>

### `sync_mode`

Тип `int` · Запись `set_sync_mode` · Чтение `get_sync_mode` · Перечисление `AnimationNodeBlendSpace2D.SyncMode` · По умолчанию `0`

Управляет синхронизацией анимаций при смешивании. См. `SyncMode` для получения информации о доступных параметрах.

<a id="entry-f8635ebe83cf98"></a>

### `x_label`

Тип `String` · Запись `set_x_label` · Чтение `get_x_label` · По умолчанию `"x"`

Имя оси X пространства смешивания.

<a id="entry-4198b3acc61879"></a>

### `y_label`

Тип `String` · Запись `set_y_label` · Чтение `get_y_label` · По умолчанию `"y"`

Имя оси Y пространства смешивания.

## Сигналы

<a id="entry-3a52909b1d75c1"></a>

### `triangles_updated()`

Вызывается каждый раз, когда создаются, удаляются треугольники пространства смешивания или когда одна из их вершин меняет положение.

## Константы и перечисления

<a id="entry-32df129ce06e42"></a>

### `BLEND_MODE_INTERPOLATED`

Значение `0` · Перечисление `BlendMode`

Интерполяция между анимациями линейная.

<a id="entry-f6c6c4172a829c"></a>

### `BLEND_MODE_DISCRETE`

Значение `1` · Перечисление `BlendMode`

Пространство смешивания воспроизводит анимацию узла анимации, к которому ближе всего позиция смешивания. Полезно для покадровой 2D-анимации.

<a id="entry-581cd42af45ad9"></a>

### `BLEND_MODE_DISCRETE_CARRY`

Значение `2` · Перечисление `BlendMode`

Аналогично `BLEND_MODE_DISCRETE`, но запускает новую анимацию с позиции воспроизведения последней анимации.

<a id="entry-67ebe8f6cd4455"></a>

### `SYNC_MODE_NONE`

Значение `0` · Перечисление `SyncMode`

Неактивные анимации замораживаются и не переходят к следующему этапу.

<a id="entry-6e43cc27dee691"></a>

### `SYNC_MODE_INDEPENDENT`

Значение `1` · Перечисление `SyncMode`

Неактивные анимации продвигаются с весом `0`. Это эквивалентно предыдущему поведению `sync = true`.

<a id="entry-913bb1fc3b53fc"></a>

### `SYNC_MODE_CYCLIC_MUTABLE`

Значение `2` · Перечисление `SyncMode`

Все анимации масштабируются по времени, чтобы оставаться синхронизированными, при этом длительность цикла динамически вычисляется на основе активных весов смешивания. Это самонормализация: отдельная анимация воспроизводится с нормальной скоростью.
**Примечание:** Если вы примените [AnimationNodeTimeSeek](type-AnimationNodeTimeSeek.md) к результату при обработке анимаций разной длины, синхронизация будет нарушена. В таких случаях рекомендуется использовать `AnimationNodeAnimation.use_custom_timeline` для выравнивания длительности анимаций.

<a id="entry-8febddb2b39c16"></a>

### `SYNC_MODE_CYCLIC_CONSTANT`

Значение `3` · Перечисление `SyncMode`

Все анимации масштабируются по времени таким образом, что каждый цикл завершается за `cyclic_length` секунд, что обеспечивает их синхронизацию независимо от их индивидуальной длины.
**Примечание:** Если вы примените [AnimationNodeTimeSeek](type-AnimationNodeTimeSeek.md) к результату при обработке анимаций разной длины, синхронизация будет нарушена. В таких случаях рекомендуется использовать `AnimationNodeAnimation.use_custom_timeline` для выравнивания длительности анимаций.

## Дополнительные методы в дампе Windows

<a id="entry-901fc3da2b2b45"></a>

### `set_min_space(min_space: Vector2) → void`

[animation_blend_space_2d.cpp, строка 317](../source/scene/bc3b4be046a9fb.html#f19)

Записывает значение свойства `min_space`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cc09444cc83eb8"></a>

### `get_min_space() → Vector2`

[animation_blend_space_2d.cpp, строка 327](../source/scene/bc3b4be046a9fb.html#f20)

Возвращает значение свойства `min_space`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-545509478a6d1e"></a>

### `set_max_space(max_space: Vector2) → void`

[animation_blend_space_2d.cpp, строка 331](../source/scene/bc3b4be046a9fb.html#f21)

Записывает значение свойства `max_space`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-587bdf21ff9303"></a>

### `get_max_space() → Vector2`

[animation_blend_space_2d.cpp, строка 341](../source/scene/bc3b4be046a9fb.html#f22)

Возвращает значение свойства `max_space`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a5aa8dfd618ad5"></a>

### `set_snap(snap: Vector2) → void`

[animation_blend_space_2d.cpp, строка 345](../source/scene/bc3b4be046a9fb.html#f23)

Записывает значение свойства `snap`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b4d1c20006f803"></a>

### `get_snap() → Vector2`

[animation_blend_space_2d.cpp, строка 349](../source/scene/bc3b4be046a9fb.html#f24)

Возвращает значение свойства `snap`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d483f678f0b38b"></a>

### `set_x_label(text: String) → void`

[animation_blend_space_2d.cpp, строка 353](../source/scene/bc3b4be046a9fb.html#f25)

Записывает значение свойства `x_label`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ab6ffde2dadc42"></a>

### `get_x_label() → String`

[animation_blend_space_2d.cpp, строка 357](../source/scene/bc3b4be046a9fb.html#f26)

Возвращает значение свойства `x_label`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-97ebbdf6b14828"></a>

### `set_y_label(text: String) → void`

[animation_blend_space_2d.cpp, строка 361](../source/scene/bc3b4be046a9fb.html#f27)

Записывает значение свойства `y_label`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-37ab6d6992cee4"></a>

### `get_y_label() → String`

[animation_blend_space_2d.cpp, строка 365](../source/scene/bc3b4be046a9fb.html#f28)

Возвращает значение свойства `y_label`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3fc82edc4a97db"></a>

### `set_auto_triangles(enable: bool) → void`

[animation_blend_space_2d.cpp, строка 781](../source/scene/bc3b4be046a9fb.html#f42)

Записывает значение свойства `auto_triangles`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-77566d3f894d06"></a>

### `get_auto_triangles() → bool`

[animation_blend_space_2d.cpp, строка 790](../source/scene/bc3b4be046a9fb.html#f43)

Возвращает значение свойства `auto_triangles`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-976fad6aef3c9e"></a>

### `set_blend_mode(mode: enum::AnimationNodeBlendSpace2D.BlendMode) → void`

[animation_blend_space_2d.cpp, строка 802](../source/scene/bc3b4be046a9fb.html#f45)

Записывает значение свойства `blend_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fde01c3f3db12b"></a>

### `get_blend_mode() → enum::AnimationNodeBlendSpace2D.BlendMode`

[animation_blend_space_2d.cpp, строка 806](../source/scene/bc3b4be046a9fb.html#f46)

Возвращает значение свойства `blend_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-437a9e20c45dab"></a>

### `set_use_sync(enable: bool) → void`

[animation_blend_space_2d.cpp, строка 811](../source/scene/bc3b4be046a9fb.html#f47)

Записывает значение свойства `sync`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-46d41f0d2f6a96"></a>

### `is_using_sync() → bool`

[animation_blend_space_2d.cpp, строка 815](../source/scene/bc3b4be046a9fb.html#f48)

Возвращает значение свойства `sync`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1890a97a94c638"></a>

### `set_sync_mode(sync_mode: enum::AnimationNodeBlendSpace2D.SyncMode) → void`

[animation_blend_space_2d.cpp, строка 820](../source/scene/bc3b4be046a9fb.html#f49)

Записывает значение свойства `sync_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6a2a7a8c81e8b7"></a>

### `get_sync_mode() → enum::AnimationNodeBlendSpace2D.SyncMode`

[animation_blend_space_2d.cpp, строка 825](../source/scene/bc3b4be046a9fb.html#f50)

Возвращает значение свойства `sync_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e85f3d48167b90"></a>

### `set_cyclic_length(length: float) → void`

[animation_blend_space_2d.cpp, строка 829](../source/scene/bc3b4be046a9fb.html#f51)

Записывает значение свойства `cyclic_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-027e464cc199c6"></a>

### `get_cyclic_length() → float`

[animation_blend_space_2d.cpp, строка 834](../source/scene/bc3b4be046a9fb.html#f52)

Возвращает значение свойства `cyclic_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/animation/animation_blend_space_2d.compat.inc](../source/scene/8c106370f14d9f.html)
- [scene/animation/animation_blend_space_2d.cpp](../source/scene/bc3b4be046a9fb.html)
