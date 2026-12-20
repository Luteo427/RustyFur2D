# AnimationTree

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationMixer](type-AnimationMixer.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationTree.xml)

Узел, используемый для расширенных анимационных переходов в [AnimationPlayer](type-AnimationPlayer.md).

Узел, используемый для расширенных анимационных переходов в [AnimationPlayer](type-AnimationPlayer.md).
**Примечание:** При связывании с [AnimationPlayer](type-AnimationPlayer.md) несколько свойств и методов соответствующего [AnimationPlayer](type-AnimationPlayer.md) не будут работать так, как ожидается. Воспроизведение и переходы должны обрабатываться только с использованием [AnimationTree](type-AnimationTree.md) и его составляющих [AnimationNode](type-AnimationNode.md). Узел [AnimationPlayer](type-AnimationPlayer.md) должен использоваться исключительно для добавления, удаления и редактирования анимаций.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Методы

<a id="entry-bc8e53b27f29f1"></a>

### `get_process_callback() → int`

Модификаторы `const`

Перечисление результата `AnimationTree.AnimationProcessCallback`

Возвращает уведомление о процессе, в котором необходимо обновить анимацию.

**deprecated** Вместо этого используйте `AnimationMixer.callback_mode_process`.

<a id="entry-61569bb870db4d"></a>

### `set_process_callback(mode: int) → void`

Аргумент `mode` · Перечисление `AnimationTree.AnimationProcessCallback`

Устанавливает уведомление о процессе, в котором необходимо обновить анимацию.

**deprecated** Вместо этого используйте `AnimationMixer.callback_mode_process`.

## Свойства

<a id="entry-4d4ac887fc4654"></a>

### `advance_expression_base_node`

Тип `NodePath` · Запись `set_advance_expression_base_node` · Чтение `get_advance_expression_base_node` · По умолчанию `NodePath(".")`

Путь к [Node](type-Node.md), используемый для оценки [AnimationNode](type-AnimationNode.md) [Expression](type-Expression.md), если он явно не указан внутри.

<a id="entry-a8ef2803484b5a"></a>

### `anim_player`

Тип `NodePath` · Запись `set_animation_player` · Чтение `get_animation_player` · По умолчанию `NodePath("")`

Путь к [AnimationPlayer](type-AnimationPlayer.md), используемому для анимации.

<a id="entry-03d8f5298b4894"></a>

### `callback_mode_discrete`

Тип `int` · Запись `set_callback_mode_discrete` · Чтение `get_callback_mode_discrete` · Переопределяет `AnimationMixer` · Перечисление `AnimationMixer.AnimationCallbackModeDiscrete` · По умолчанию `2`

Свойство унаследовано от [AnimationMixer](type-AnimationMixer.md). Здесь приведено значение для AnimationTree.

Обычно дорожки можно установить на `Animation.UPDATE_DISCRETE` для редкого обновления, обычно при использовании ближайшей интерполяции.
Однако при смешивании с `Animation.UPDATE_CONTINUOUS` рассматриваются несколько результатов. `callback_mode_discrete` указывает это явно. См. также `AnimationCallbackModeDiscrete`.
Чтобы смешанные результаты выглядели хорошо, рекомендуется установить это на `ANIMATION_CALLBACK_MODE_DISCRETE_FORCE_CONTINUOUS` для обновления каждого кадра во время смешивания. Существуют другие значения для совместимости, и они хороши, если смешивания нет, но не так, могут создавать артефакты.

<a id="entry-a3490796aea82b"></a>

### `deterministic`

Тип `bool` · Запись `set_deterministic` · Чтение `is_deterministic` · Переопределяет `AnimationMixer` · По умолчанию `true`

Свойство унаследовано от [AnimationMixer](type-AnimationMixer.md). Здесь приведено значение для AnimationTree.

Если `true`, смешивание использует детерминированный алгоритм. Общий вес не нормализуется, а результат накапливается с начальным значением (`0` или анимацией `"RESET"`, если она присутствует).
Это означает, что если общий объем смешивания равен `0.0`, результат равен анимации `"RESET"`. 
Если количество дорожек между смешанными анимациями отличается, анимация с отсутствующей дорожкой обрабатывается так, как если бы она имела начальное значение.
Если `false`, смешивание не использует детерминированный алгоритм. Общий вес нормализуется и всегда `1.0`. Если количество дорожек между смешанными анимациями отличается, ничего не делается для анимации, в которой отсутствует дорожка.
**Примечание:** В [AnimationTree](type-AnimationTree.md) смешивание с [AnimationNodeAdd2](type-AnimationNodeAdd2.md), [AnimationNodeAdd3](type-AnimationNodeAdd3.md), [AnimationNodeSub2](type-AnimationNodeSub2.md) или весом больше `1.0` может привести к неожиданным результатам.
Например, если [AnimationNodeAdd2](type-AnimationNodeAdd2.md) смешивает два узла с количеством `1.0`, то общий вес составит `2.0`, но он будет нормализован, чтобы сделать общее количество `1.0`, а результат будет равен [AnimationNodeBlend2](type-AnimationNodeBlend2.md) с количеством `0.5`.

<a id="entry-1011f50f40e8f5"></a>

### `tree_root`

Тип `AnimationRootNode` · Запись `set_tree_root` · Чтение `get_tree_root`

Корневой узел анимации этого [AnimationTree](type-AnimationTree.md). См. [AnimationRootNode](type-AnimationRootNode.md).

## Сигналы

<a id="entry-a97cdda576b01d"></a>

### `animation_player_changed()`

Вызывается при изменении `anim_player`.

## Константы и перечисления

<a id="entry-cb23c645509903"></a>

### `ANIMATION_PROCESS_PHYSICS`

Значение `0` · Перечисление `AnimationProcessCallback`

**deprecated** См. `AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_PHYSICS`.

<a id="entry-7c33dffff19326"></a>

### `ANIMATION_PROCESS_IDLE`

Значение `1` · Перечисление `AnimationProcessCallback`

**deprecated** См. `AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_IDLE`.

<a id="entry-456a2a41057b1d"></a>

### `ANIMATION_PROCESS_MANUAL`

Значение `2` · Перечисление `AnimationProcessCallback`

**deprecated** См. `AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL`.

## Дополнительные методы в дампе Windows

<a id="entry-c0630733f2a37d"></a>

### `set_tree_root(animation_node: AnimationRootNode) → void`

Записывает значение свойства `tree_root`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1472966cf59e62"></a>

### `get_tree_root() → AnimationRootNode`

Возвращает значение свойства `tree_root`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-49a4adb980e2f2"></a>

### `set_advance_expression_base_node(path: NodePath) → void`

[animation_tree.cpp, строка 733](../source/scene/47d98bbc16960a.html#f54)

Записывает значение свойства `advance_expression_base_node`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d73066c51d1183"></a>

### `get_advance_expression_base_node() → NodePath`

[animation_tree.cpp, строка 737](../source/scene/47d98bbc16960a.html#f55)

Возвращает значение свойства `advance_expression_base_node`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e2521fe6378c1f"></a>

### `set_animation_player(path: NodePath) → void`

[animation_tree.cpp, строка 979](../source/scene/47d98bbc16960a.html#f68)

Записывает значение свойства `anim_player`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9924c381a0a10c"></a>

### `get_animation_player() → NodePath`

[animation_tree.cpp, строка 992](../source/scene/47d98bbc16960a.html#f69)

Возвращает значение свойства `anim_player`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/animation/animation_tree.compat.inc](../source/scene/6467066bd53790.html)
- [scene/animation/animation_tree.cpp](../source/scene/47d98bbc16960a.html)
- [scene/animation/animation_tree.h](../source/scene/5d2b25bb214a34.html)
