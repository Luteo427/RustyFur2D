# AnimationNodeTransition

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationNodeSync](type-AnimationNodeSync.md) → [AnimationNode](type-AnimationNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeTransition.xml)

Переход внутри [AnimationTree](type-AnimationTree.md), соединяющий две [AnimationNode](type-AnimationNode.md)-ы.

Простой конечный автомат для случаев, не требующих более продвинутого [AnimationNodeStateMachine](type-AnimationNodeStateMachine.md). Анимации можно подключать к входам и можно указывать время перехода.
После установки запроса и изменения воспроизведения анимации узел перехода автоматически очищает запрос на следующем кадре процесса, устанавливая его значение `transition_request` пустым.
**Примечание:** При использовании кросс-фейда `current_state` и `current_index` изменяются на следующее состояние сразу после начала кросс-фейда.



```gdscript
# Воспроизвести дочернюю анимацию, подключенную к порту «state_2».
animation_tree.set("parameters/Transition/transition_request", "state_2")
# Альтернативный синтаксис (тот же результат, что и выше).
animation_tree["parameters/Transition/transition_request"] = "state_2"

# Получить название текущего состояния (только для чтения).
animation_tree.get("parameters/Transition/current_state")
# Альтернативный синтаксис (тот же результат, что и выше).
animation_tree["parameters/Transition/current_state"]

# Получить текущий индекс состояния (только для чтения).
animation_tree.get("parameters/Transition/current_index")
# Альтернативный синтаксис (тот же результат, что и выше).
animation_tree["parameters/Transition/current_index"]
```




```csharp
// Воспроизвести дочернюю анимацию, подключенную к порту «state_2».
animationTree.Set("parameters/Transition/transition_request", "state_2");

// Получить название текущего состояния (только для чтения).
animationTree.Get("parameters/Transition/current_state");

// Получить текущий индекс состояния (только для чтения).
animationTree.Get("parameters/Transition/current_index");
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)
- [3D Platformer Demo](https://godotengine.org/asset-library/asset/2748)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Методы

<a id="entry-fca96ec1b4b2cc"></a>

### `is_input_loop_broken_at_end(input: int) → bool`

[animation_blend_tree.cpp, строка 1270](../source/scene/5f60b407f682f6.html#f114)

Модификаторы `const`

Возвращает, прерывает ли анимация цикл в конце цикла для перехода.

<a id="entry-c022768a3eebf5"></a>

### `is_input_reset(input: int) → bool`

[animation_blend_tree.cpp, строка 1280](../source/scene/5f60b407f682f6.html#f116)

Модификаторы `const`

Возвращает, перезапускается ли анимация при переходе от одной анимации к другой.

<a id="entry-2dd0797c4a3dc9"></a>

### `is_input_set_as_auto_advance(input: int) → bool`

[animation_blend_tree.cpp, строка 1260](../source/scene/5f60b407f682f6.html#f112)

Модификаторы `const`

Возвращает `true`, если для указанного индекса `input` включен авто-переход.

<a id="entry-41dcb0756a341f"></a>

### `set_input_as_auto_advance(input: int, enable: bool) → void`

[animation_blend_tree.cpp, строка 1255](../source/scene/5f60b407f682f6.html#f111)

Включает или отключает автоматическое продвижение для заданного индекса `input`. Если включено, состояние изменяется на следующий ввод после однократного воспроизведения анимации. Если включено для последнего состояния ввода, оно циклически возвращается к первому.

<a id="entry-f89f1271dee923"></a>

### `set_input_break_loop_at_end(input: int, enable: bool) → void`

[animation_blend_tree.cpp, строка 1265](../source/scene/5f60b407f682f6.html#f113)

Если `true`, прерывает цикл в конце цикла перехода, даже если анимация зациклена.

<a id="entry-600b415d499d88"></a>

### `set_input_reset(input: int, enable: bool) → void`

[animation_blend_tree.cpp, строка 1275](../source/scene/5f60b407f682f6.html#f115)

Если `true`, анимация назначения перезапускается при переходе анимации.

## Свойства

<a id="entry-1aef788e0824bf"></a>

### `allow_transition_to_self`

Тип `bool` · Запись `set_allow_transition_to_self` · Чтение `is_allow_transition_to_self` · По умолчанию `false`

Если `true`, разрешает переход в состояние self. Когда опция сброса включена во входных данных, анимация перезапускается. Если `false`, при переходе в состояние self ничего не происходит.

<a id="entry-761091e8db798a"></a>

### `input_count`

Тип `int` · Запись `set_input_count` · Чтение `get_input_count` · По умолчанию `0`

Количество включенных входных портов для этого узла анимации.

<a id="entry-b8853f13f714ea"></a>

### `xfade_curve`

Тип `Curve` · Запись `set_xfade_curve` · Чтение `get_xfade_curve`

Определяет, как плавно смягчается перекрестное затухание между анимациями. Если пусто, переход будет линейным. Должен быть единицей [Curve](type-Curve.md).

<a id="entry-6cec17e929b2a8"></a>

### `xfade_time`

Тип `float` · Запись `set_xfade_time` · Чтение `get_xfade_time` · По умолчанию `0.0`

Время кросс-фейдинга (в секундах) между каждой анимацией, подключенной к входам.
**Примечание:** [AnimationNodeTransition](type-AnimationNodeTransition.md) переходит в текущее состояние сразу после начала затухания. Точное оставшееся время можно вывести только из основной анимации. Когда [AnimationNodeOutput](type-AnimationNodeOutput.md) считается самым верхним по потоку, то `xfade_time` не масштабируется в зависимости от дельты нижнего потока. См. также `AnimationNodeOneShot.fadeout_time`.

## Дополнительные методы в дампе Windows

<a id="entry-55e473903ac56f"></a>

### `set_input_count(input_count: int) → void`

[animation_blend_tree.cpp, строка 1219](../source/scene/5f60b407f682f6.html#f107)

Записывает значение свойства `input_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-db5a49cdf9cede"></a>

### `set_xfade_time(time: float) → void`

[animation_blend_tree.cpp, строка 1285](../source/scene/5f60b407f682f6.html#f117)

Записывает значение свойства `xfade_time`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cff1af2355852d"></a>

### `get_xfade_time() → float`

[animation_blend_tree.cpp, строка 1289](../source/scene/5f60b407f682f6.html#f118)

Возвращает значение свойства `xfade_time`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-198e646bfe76c2"></a>

### `set_xfade_curve(curve: Curve) → void`

[animation_blend_tree.cpp, строка 1293](../source/scene/5f60b407f682f6.html#f119)

Записывает значение свойства `xfade_curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-102dc62d623afe"></a>

### `get_xfade_curve() → Curve`

[animation_blend_tree.cpp, строка 1297](../source/scene/5f60b407f682f6.html#f120)

Возвращает значение свойства `xfade_curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1bef2c52fff3fb"></a>

### `set_allow_transition_to_self(enable: bool) → void`

[animation_blend_tree.cpp, строка 1301](../source/scene/5f60b407f682f6.html#f121)

Записывает значение свойства `allow_transition_to_self`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6d00c384df2d43"></a>

### `is_allow_transition_to_self() → bool`

[animation_blend_tree.cpp, строка 1305](../source/scene/5f60b407f682f6.html#f122)

Возвращает значение свойства `allow_transition_to_self`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/animation/animation_blend_tree.cpp](../source/scene/5f60b407f682f6.html)
