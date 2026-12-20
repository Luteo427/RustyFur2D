# AnimationNodeBlendSpace1D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationRootNode](type-AnimationRootNode.md) → [AnimationNode](type-AnimationNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeBlendSpace1D.xml)

Набор [AnimationRootNode](type-AnimationRootNode.md), размещенных на виртуальной оси, плавно переходящих между двумя соседними. Используется [AnimationTree](type-AnimationTree.md).

Ресурс, используемый [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md).
[AnimationNodeBlendSpace1D](type-AnimationNodeBlendSpace1D.md) представляет собой виртуальную ось, на которую можно добавить любой тип [AnimationRootNode](type-AnimationRootNode.md) с помощью `add_blend_point`. Выводит линейную смесь двух [AnimationRootNode](type-AnimationRootNode.md), смежных с текущим значением.
Вы можете задать пределы оси с помощью `min_space` и `max_space`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)

## Методы

<a id="entry-a1c82d4e05d492"></a>

### `add_blend_point(node: AnimationRootNode, pos: float, at_index: int = -1, name: StringName = &"") → void`

[animation_blend_space_1d.cpp, строка 161](../source/scene/8c7720e0e4a364.html#f9)

Добавляет новую точку с именем `name`, соответствующую узлу `node` на виртуальной оси в позиции, заданной параметром `pos`. Вы можете вставить её в указанный индекс, используя аргумент `at_index`. Если оставить значение по умолчанию для `at_index`, точка будет добавлена в конец массива точек смешивания.
**Примечание:** Если имя не указано, в качестве идентификатора используется индекс. В будущем пустые имена будут объявлены устаревшими, поэтому рекомендуется явно передавать имя.

<a id="entry-1bc562005b323d"></a>

### `find_blend_point_by_name(name: StringName) → int`

[animation_blend_space_1d.cpp, строка 242](../source/scene/8c7720e0e4a364.html#f16)

Модификаторы `const`

Возвращает индекс точки смешения с заданным `name`. Возвращает `-1`, если точка смешения с таким именем не найдена.

<a id="entry-2969e76eecf3d4"></a>

### `get_blend_point_count() → int`

[animation_blend_space_1d.cpp, строка 271](../source/scene/8c7720e0e4a364.html#f18)

Модификаторы `const`

Возвращает количество точек на оси смешивания.

<a id="entry-17eab1105c97de"></a>

### `get_blend_point_name(point: int) → StringName`

[animation_blend_space_1d.cpp, строка 236](../source/scene/8c7720e0e4a364.html#f15)

Модификаторы `const`

Возвращает имя точки смешения по индексу `point`.

<a id="entry-7d968b68094afd"></a>

### `get_blend_point_node(point: int) → AnimationRootNode`

[animation_blend_space_1d.cpp, строка 219](../source/scene/8c7720e0e4a364.html#f13)

Модификаторы `const`

Возвращает [AnimationNode](type-AnimationNode.md), на который ссылается точка с индексом `point`.

<a id="entry-c6bbc8450cf61d"></a>

### `get_blend_point_position(point: int) → float`

[animation_blend_space_1d.cpp, строка 214](../source/scene/8c7720e0e4a364.html#f12)

Модификаторы `const`

Возвращает положение точки с индексом `point`.

<a id="entry-702b3d86aefaea"></a>

### `remove_blend_point(point: int) → void`

[animation_blend_space_1d.cpp, строка 251](../source/scene/8c7720e0e4a364.html#f17)

Удаляет точку с индексом `point` из оси смешивания.

<a id="entry-956a74fd9bd603"></a>

### `reorder_blend_point(from_index: int, to_index: int) → void`

[animation_blend_space_1d.cpp, строка 275](../source/scene/8c7720e0e4a364.html#f19)

Меняет местами точки смешивания в индексах `from_index` и `to_index`, заменив их позиции и свойства.

<a id="entry-813595dfd80496"></a>

### `set_blend_point_name(point: int, name: StringName) → void`

[animation_blend_space_1d.cpp, строка 224](../source/scene/8c7720e0e4a364.html#f14)

Задает имя точки смешивания по индексу `point`. Если имя конфликтует с существующей точкой, будет автоматически сгенерировано уникальное имя.

<a id="entry-ced14e4266f62b"></a>

### `set_blend_point_node(point: int, node: AnimationRootNode) → void`

[animation_blend_space_1d.cpp, строка 199](../source/scene/8c7720e0e4a364.html#f11)

Изменяет [AnimationNode](type-AnimationNode.md), на который ссылается точка с индексом `point`.

<a id="entry-04ffcbc8f99d4f"></a>

### `set_blend_point_position(point: int, pos: float) → void`

[animation_blend_space_1d.cpp, строка 193](../source/scene/8c7720e0e4a364.html#f10)

Обновляет положение точки с индексом `point` на оси смешивания.

## Свойства

<a id="entry-7790a1e76886df"></a>

### `blend_mode`

Тип `int` · Запись `set_blend_mode` · Чтение `get_blend_mode` · Перечисление `AnimationNodeBlendSpace1D.BlendMode` · По умолчанию `0`

Управляет интерполяцией между анимациями.

<a id="entry-b4e0153d7a2950"></a>

### `cyclic_length`

Тип `float` · Запись `set_cyclic_length` · Чтение `get_cyclic_length` · По умолчанию `0.0`

Длительность цикла в секундах, используемая `SYNC_MODE_CYCLIC_CONSTANT`. Все анимации масштабируются по времени таким образом, чтобы за этот период они завершили один полный цикл. Для применения циклической синхронизации значение должно быть больше `0`.

<a id="entry-befb561e735c8e"></a>

### `max_space`

Тип `float` · Запись `set_max_space` · Чтение `get_max_space` · По умолчанию `1.0`

Верхний предел оси пространства смешивания для положения точек. См. `add_blend_point`.

<a id="entry-c1103294523870"></a>

### `min_space`

Тип `float` · Запись `set_min_space` · Чтение `get_min_space` · По умолчанию `-1.0`

Нижний предел оси пространства смешивания для положения точек. См. `add_blend_point`.

<a id="entry-74f41318e1a395"></a>

### `snap`

Тип `float` · Запись `set_snap` · Чтение `get_snap` · По умолчанию `0.1`

Приращение позиции для привязки при перемещении точки по оси.

<a id="entry-340237c58fd01d"></a>

### `sync`

Тип `bool` · Запись `set_use_sync` · Чтение `is_using_sync`

Если `true`, режим синхронизации включен (эквивалентно `SYNC_MODE_INDEPENDENT`). Это свойство сохранено для обратной совместимости.

**deprecated** Вместо этого используйте `sync_mode`.

<a id="entry-888ed899ecf1c7"></a>

### `sync_mode`

Тип `int` · Запись `set_sync_mode` · Чтение `get_sync_mode` · Перечисление `AnimationNodeBlendSpace1D.SyncMode` · По умолчанию `0`

Управляет синхронизацией анимаций при смешивании. См. `SyncMode` для получения информации о доступных параметрах.

<a id="entry-c919ee0f04ddb2"></a>

### `value_label`

Тип `String` · Запись `set_value_label` · Чтение `get_value_label` · По умолчанию `"value"`

Метка виртуальной оси пространства смешивания.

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

<a id="entry-25eebc489856f8"></a>

### `set_min_space(min_space: float) → void`

[animation_blend_space_1d.cpp, строка 291](../source/scene/8c7720e0e4a364.html#f20)

Записывает значение свойства `min_space`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6be1162600253d"></a>

### `get_min_space() → float`

[animation_blend_space_1d.cpp, строка 299](../source/scene/8c7720e0e4a364.html#f21)

Возвращает значение свойства `min_space`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5557a859552af4"></a>

### `set_max_space(max_space: float) → void`

[animation_blend_space_1d.cpp, строка 303](../source/scene/8c7720e0e4a364.html#f22)

Записывает значение свойства `max_space`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-48aa037294b7a5"></a>

### `get_max_space() → float`

[animation_blend_space_1d.cpp, строка 311](../source/scene/8c7720e0e4a364.html#f23)

Возвращает значение свойства `max_space`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f7a72539448ff9"></a>

### `set_snap(snap: float) → void`

[animation_blend_space_1d.cpp, строка 315](../source/scene/8c7720e0e4a364.html#f24)

Записывает значение свойства `snap`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d914e0c41fb64a"></a>

### `get_snap() → float`

[animation_blend_space_1d.cpp, строка 319](../source/scene/8c7720e0e4a364.html#f25)

Возвращает значение свойства `snap`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-10c2f4fcb42345"></a>

### `set_value_label(text: String) → void`

[animation_blend_space_1d.cpp, строка 323](../source/scene/8c7720e0e4a364.html#f26)

Записывает значение свойства `value_label`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a37f604b7d3e2b"></a>

### `get_value_label() → String`

[animation_blend_space_1d.cpp, строка 327](../source/scene/8c7720e0e4a364.html#f27)

Возвращает значение свойства `value_label`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bb5175b38057fe"></a>

### `set_blend_mode(mode: enum::AnimationNodeBlendSpace1D.BlendMode) → void`

[animation_blend_space_1d.cpp, строка 331](../source/scene/8c7720e0e4a364.html#f28)

Записывает значение свойства `blend_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bca68806fb9a47"></a>

### `get_blend_mode() → enum::AnimationNodeBlendSpace1D.BlendMode`

[animation_blend_space_1d.cpp, строка 335](../source/scene/8c7720e0e4a364.html#f29)

Возвращает значение свойства `blend_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-437a9e20c45dab"></a>

### `set_use_sync(enable: bool) → void`

[animation_blend_space_1d.cpp, строка 340](../source/scene/8c7720e0e4a364.html#f30)

Записывает значение свойства `sync`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-46d41f0d2f6a96"></a>

### `is_using_sync() → bool`

[animation_blend_space_1d.cpp, строка 344](../source/scene/8c7720e0e4a364.html#f31)

Возвращает значение свойства `sync`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-812c73daf19a09"></a>

### `set_sync_mode(sync_mode: enum::AnimationNodeBlendSpace1D.SyncMode) → void`

[animation_blend_space_1d.cpp, строка 349](../source/scene/8c7720e0e4a364.html#f32)

Записывает значение свойства `sync_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b2959be258c3fe"></a>

### `get_sync_mode() → enum::AnimationNodeBlendSpace1D.SyncMode`

[animation_blend_space_1d.cpp, строка 354](../source/scene/8c7720e0e4a364.html#f33)

Возвращает значение свойства `sync_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e85f3d48167b90"></a>

### `set_cyclic_length(length: float) → void`

[animation_blend_space_1d.cpp, строка 358](../source/scene/8c7720e0e4a364.html#f34)

Записывает значение свойства `cyclic_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-027e464cc199c6"></a>

### `get_cyclic_length() → float`

[animation_blend_space_1d.cpp, строка 363](../source/scene/8c7720e0e4a364.html#f35)

Возвращает значение свойства `cyclic_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/animation/animation_blend_space_1d.compat.inc](../source/scene/51231b88b2d7f2.html)
- [scene/animation/animation_blend_space_1d.cpp](../source/scene/8c7720e0e4a364.html)
