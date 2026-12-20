# AnimationNodeAnimation

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationRootNode](type-AnimationRootNode.md) → [AnimationNode](type-AnimationNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeAnimation.xml)

Входная анимация для [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md).

Ресурс для добавления в [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md). Имеет только один выходной порт, использующий свойство `animation`. Используется как вход для [AnimationNode](type-AnimationNode.md), которые смешивают анимации.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)
- [3D Platformer Demo](https://godotengine.org/asset-library/asset/2748)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Свойства

<a id="entry-8237fa407ba06d"></a>

### `advance_on_start`

Тип `bool` · Запись `set_advance_on_start` · Чтение `is_advance_on_start` · По умолчанию `false`

Если `true`, при получении запроса на воспроизведение анимации с начала первый кадр не отрисовывается, а только обрабатывается, и воспроизведение начинается со следующего кадра.
См. также примечания к `AnimationPlayer.play`.

<a id="entry-7c167590df2785"></a>

### `animation`

Тип `StringName` · Запись `set_animation` · Чтение `get_animation` · По умолчанию `&""`

Анимация для использования в качестве вывода. Это одна из анимаций, предоставленных `AnimationTree.anim_player`.

<a id="entry-814f2c14f2afa2"></a>

### `loop_mode`

Тип `int` · Запись `set_loop_mode` · Чтение `get_loop_mode` · Перечисление `Animation.LoopMode`

Если `use_custom_timeline` равен `true`, переопределите настройки цикла исходного ресурса [Animation](type-Animation.md) на значение.
**Примечание:** Если `Animation.loop_mode` не установлен на цикл, параметр `Animation.track_set_interpolation_loop_wrap` не будет учитываться. Если вы не можете получить ожидаемое поведение, рассмотрите возможность дублирования ресурса [Animation](type-Animation.md) и изменения настроек цикла.

<a id="entry-866d74052d3fa4"></a>

### `play_mode`

Тип `int` · Запись `set_play_mode` · Чтение `get_play_mode` · Перечисление `AnimationNodeAnimation.PlayMode` · По умолчанию `0`

Определяет направление воспроизведения анимации.

<a id="entry-bce9852d144df6"></a>

### `start_offset`

Тип `float` · Запись `set_start_offset` · Чтение `get_start_offset`

Если `use_custom_timeline` равно `true`, сместите начальную позицию анимации. 
Это полезно для настройки того, какая нога ступает первой в 3D-анимации ходьбы.

<a id="entry-03bf7d154b2cb2"></a>

### `stretch_time_scale`

Тип `bool` · Запись `set_stretch_time_scale` · Чтение `is_stretching_time_scale`

Если `true`, масштабирует время так, чтобы длина, указанная в `timeline_length`, была одним циклом.
Это полезно для сопоставления периодов анимации ходьбы и бега.
Если `false`, исходная длина анимации соблюдается. Если установить цикл на `loop_mode`, анимация будет циклично повторяться в `timeline_length`.

<a id="entry-3b286de5348786"></a>

### `timeline_length`

Тип `float` · Запись `set_timeline_length` · Чтение `get_timeline_length`

Длительность пользовательской временной шкалы.
Если `stretch_time_scale` имеет значение `true`, анимация масштабируется до этой длительности.

<a id="entry-b72a23f68253ac"></a>

### `use_custom_timeline`

Тип `bool` · Запись `set_use_custom_timeline` · Чтение `is_using_custom_timeline` · По умолчанию `false`

Если `true`, [AnimationNode](type-AnimationNode.md) предоставляет анимацию на основе ресурса [Animation](type-Animation.md) с некоторыми скорректированными параметрами.

## Константы и перечисления

<a id="entry-d4ccf959ad156d"></a>

### `PLAY_MODE_FORWARD`

Значение `0` · Перечисление `PlayMode`

Воспроизводит анимацию в прямом направлении.

<a id="entry-944250082cb8f5"></a>

### `PLAY_MODE_BACKWARD`

Значение `1` · Перечисление `PlayMode`

Воспроизводит анимацию в обратном направлении.

## Дополнительные методы в дампе Windows

<a id="entry-59a11438a1a16e"></a>

### `set_animation(name: StringName) → void`

[animation_blend_tree.cpp, строка 38](../source/scene/5f60b407f682f6.html#f0)

Записывает значение свойства `animation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d292e70fcd6cbf"></a>

### `get_animation() → StringName`

[animation_blend_tree.cpp, строка 50](../source/scene/5f60b407f682f6.html#f1)

Возвращает значение свойства `animation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cf03b82a46aba6"></a>

### `set_play_mode(mode: enum::AnimationNodeAnimation.PlayMode) → void`

[animation_blend_tree.cpp, строка 313](../source/scene/5f60b407f682f6.html#f8)

Записывает значение свойства `play_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ae3c3f43df67f0"></a>

### `get_play_mode() → enum::AnimationNodeAnimation.PlayMode`

[animation_blend_tree.cpp, строка 317](../source/scene/5f60b407f682f6.html#f9)

Возвращает значение свойства `play_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7447f53a5b452b"></a>

### `set_advance_on_start(advance_on_start: bool) → void`

[animation_blend_tree.cpp, строка 329](../source/scene/5f60b407f682f6.html#f12)

Записывает значение свойства `advance_on_start`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b7a3e62751de4e"></a>

### `is_advance_on_start() → bool`

[animation_blend_tree.cpp, строка 333](../source/scene/5f60b407f682f6.html#f13)

Возвращает значение свойства `advance_on_start`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4fee5c692279a4"></a>

### `set_use_custom_timeline(use_custom_timeline: bool) → void`

[animation_blend_tree.cpp, строка 337](../source/scene/5f60b407f682f6.html#f14)

Записывает значение свойства `use_custom_timeline`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fd283d65fb3232"></a>

### `is_using_custom_timeline() → bool`

[animation_blend_tree.cpp, строка 342](../source/scene/5f60b407f682f6.html#f15)

Возвращает значение свойства `use_custom_timeline`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-80a291d2840c25"></a>

### `set_timeline_length(timeline_length: float) → void`

[animation_blend_tree.cpp, строка 346](../source/scene/5f60b407f682f6.html#f16)

Записывает значение свойства `timeline_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7d37a46909a393"></a>

### `get_timeline_length() → float`

[animation_blend_tree.cpp, строка 350](../source/scene/5f60b407f682f6.html#f17)

Возвращает значение свойства `timeline_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-220ec8a43323ba"></a>

### `set_stretch_time_scale(stretch_time_scale: bool) → void`

[animation_blend_tree.cpp, строка 354](../source/scene/5f60b407f682f6.html#f18)

Записывает значение свойства `stretch_time_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a9b0aaa3376a5b"></a>

### `is_stretching_time_scale() → bool`

[animation_blend_tree.cpp, строка 359](../source/scene/5f60b407f682f6.html#f19)

Возвращает значение свойства `stretch_time_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ddea71fecd4d8b"></a>

### `set_start_offset(start_offset: float) → void`

[animation_blend_tree.cpp, строка 363](../source/scene/5f60b407f682f6.html#f20)

Записывает значение свойства `start_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8957afbf980ec7"></a>

### `get_start_offset() → float`

[animation_blend_tree.cpp, строка 367](../source/scene/5f60b407f682f6.html#f21)

Возвращает значение свойства `start_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f38b01242ef6f4"></a>

### `set_loop_mode(loop_mode: enum::Animation.LoopMode) → void`

[animation_blend_tree.cpp, строка 371](../source/scene/5f60b407f682f6.html#f22)

Записывает значение свойства `loop_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-30ba45c45c7579"></a>

### `get_loop_mode() → enum::Animation.LoopMode`

[animation_blend_tree.cpp, строка 375](../source/scene/5f60b407f682f6.html#f23)

Возвращает значение свойства `loop_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/animation/animation_blend_tree.cpp](../source/scene/5f60b407f682f6.html)
- [scene/animation/animation_blend_tree.h](../source/scene/3e9e3b54179e78.html)
