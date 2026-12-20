# AnimationNodeOneShot

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationNodeSync](type-AnimationNodeSync.md) → [AnimationNode](type-AnimationNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeOneShot.xml)

Воспроизводит анимацию один раз в [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md).

Ресурс для добавления в [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md). Этот узел анимации выполнит поданимацию и вернется после ее завершения. Можно настроить время смешивания для появления и исчезновения, а также фильтры.
После установки запроса и изменения воспроизведения анимации узел one-shot автоматически очищает запрос на следующем кадре процесса, устанавливая его значение `request` на `ONE_SHOT_REQUEST_NONE`.



```gdscript
# Воспроизвести дочернюю анимацию, подключенную к порту "shot".
animation_tree.set("parameters/OneShot/request", AnimationNodeOneShot.ONE_SHOT_REQUEST_FIRE)
Альтернативный синтаксис (тот же результат, что и выше).
animation_tree["parameters/OneShot/request"] = AnimationNodeOneShot.ONE_SHOT_REQUEST_FIRE

# Прервать дочернюю анимацию, подключенную к порту «выстрел».
animation_tree.set("parameters/OneShot/request", AnimationNodeOneShot.ONE_SHOT_REQUEST_ABORT)
# Альтернативный синтаксис (тот же результат, что и выше).
animation_tree["parameters/OneShot/request"] = AnimationNodeOneShot.ONE_SHOT_REQUEST_ABORT

# Отменить дочернюю анимацию с затуханием, подключенным к порту «выстрел».
animation_tree.set("parameters/OneShot/request", AnimationNodeOneShot.ONE_SHOT_REQUEST_FADE_OUT)
# Альтернативный синтаксис (тот же результат, что и выше).
animation_tree["parameters/OneShot/request"] = AnimationNodeOneShot.ONE_SHOT_REQUEST_FADE_OUT

# Получить текущее состояние (только чтение).
animation_tree.get("parameters/OneShot/active")
# Альтернативный синтаксис (тот же результат, что и выше).
animation_tree["parameters/OneShot/active"]

# Получить текущее внутреннее состояние (только для чтения).
animation_tree.get("parameters/OneShot/internal_active")
# Альтернативный синтаксис (тот же результат, что и выше).
animation_tree["parameters/OneShot/internal_active"]
```




```csharp
// Воспроизвести дочернюю анимацию, подключенную к порту «выстрел».
animationTree.Set("parameters/OneShot/request", (int)AnimationNodeOneShot.OneShotRequest.Fire);

//Прервать дочернюю анимацию, подключенную к порту «shot».
animationTree.Set("parameters/OneShot/request", (int)AnimationNodeOneShot.OneShotRequest.Abort);

// Прервать дочернюю анимацию с затуханием, подключенную к порту «shot».
animationTree.Set("parameters/OneShot/request", (int)AnimationNodeOneShot.OneShotRequest.FadeOut);

// Получить текущее состояние (только чтение).
animationTree.Get("parameters/OneShot/active");

// Получить текущее внутреннее состояние (только для чтения).
animationTree.Get("parameters/OneShot/internal_active");
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Свойства

<a id="entry-c0e4bf2ec389d5"></a>

### `abort_on_reset`

Тип `bool` · Запись `set_abort_on_reset` · Чтение `is_aborted_on_reset` · По умолчанию `false`

Если `true`, то при возобновлении анимации с перезагрузкой после предыдущего прерывания, она будет прервана.

<a id="entry-224ccc26a7ceb6"></a>

### `autorestart`

Тип `bool` · Запись `set_autorestart` · Чтение `has_autorestart` · По умолчанию `false`

Если `true`, суб-анимация автоматически перезапустится после завершения.
Другими словами, чтобы начать автоматический перезапуск, анимация должна быть воспроизведена один раз с запросом `ONE_SHOT_REQUEST_FIRE`. Запрос `ONE_SHOT_REQUEST_ABORT` останавливает автоматический перезапуск, но он не отключает сам `autorestart`. Таким образом, запрос `ONE_SHOT_REQUEST_FIRE` снова запустит автоматический перезапуск.

<a id="entry-92ec11ff456797"></a>

### `autorestart_delay`

Тип `float` · Запись `set_autorestart_delay` · Чтение `get_autorestart_delay` · По умолчанию `1.0`

Задержка, после которой срабатывает автоматический перезапуск, в секундах.

<a id="entry-f9448f936726e2"></a>

### `autorestart_random_delay`

Тип `float` · Запись `set_autorestart_random_delay` · Чтение `get_autorestart_random_delay` · По умолчанию `0.0`

Если `autorestart` имеет значение `true`, к `autorestart_delay` будет добавлена случайная дополнительная задержка (в секундах) между 0 и этим значением.

<a id="entry-9c720d3d275c4d"></a>

### `break_loop_at_end`

Тип `bool` · Запись `set_break_loop_at_end` · Чтение `is_loop_broken_at_end` · По умолчанию `false`

Если `true`, прерывает цикл в конце цикла перехода, даже если анимация зациклена.

<a id="entry-2285fd267392d8"></a>

### `fadein_curve`

Тип `Curve` · Запись `set_fadein_curve` · Чтение `get_fadein_curve`

Определяет, как плавно смягчается перекрестное затухание между анимациями. Если пусто, переход будет линейным. Должен быть единицей [Curve](type-Curve.md).

<a id="entry-459c77fbf9b535"></a>

### `fadein_time`

Тип `float` · Запись `set_fadein_time` · Чтение `get_fadein_time` · По умолчанию `0.0`

Длительность начального затухания. Например, если задать значение `1.0` для анимации длиной 5 секунд, то будет создано перекрестное затухание, которое начинается с 0 секунды и заканчивается на 1 секунде во время анимации.
**Примечание:** [AnimationNodeOneShot](type-AnimationNodeOneShot.md) переводит текущее состояние после завершения затухания.

<a id="entry-e5995adde02eaa"></a>

### `fadeout_curve`

Тип `Curve` · Запись `set_fadeout_curve` · Чтение `get_fadeout_curve`

Определяет, как плавно смягчается перекрестное затухание между анимациями. Если пусто, переход будет линейным. Должен быть единицей [Curve](type-Curve.md).

<a id="entry-b968142b799d29"></a>

### `fadeout_time`

Тип `float` · Запись `set_fadeout_time` · Чтение `get_fadeout_time` · По умолчанию `0.0`

Длительность конечного затухания. Например, если задать значение `1.0` для анимации длиной 5 секунд, то будет создано перекрестное затухание, которое начинается на 4 секунде и заканчивается на 5 секунде во время анимации.
**Примечание:** [AnimationNodeOneShot](type-AnimationNodeOneShot.md) переводит текущее состояние после завершения затухания.

<a id="entry-39fe58bd308b93"></a>

### `mix_mode`

Тип `int` · Запись `set_mix_mode` · Чтение `get_mix_mode` · Перечисление `AnimationNodeOneShot.MixMode` · По умолчанию `0`

Тип смешивания.

## Константы и перечисления

<a id="entry-ef12dd405bee99"></a>

### `ONE_SHOT_REQUEST_NONE`

Значение `0` · Перечисление `OneShotRequest`

Состояние запроса по умолчанию. Ничего не сделано.

<a id="entry-c69c1e379673ef"></a>

### `ONE_SHOT_REQUEST_FIRE`

Значение `1` · Перечисление `OneShotRequest`

Запрос на воспроизведение анимации подключен к порту "shot".

<a id="entry-1f9788f716807a"></a>

### `ONE_SHOT_REQUEST_ABORT`

Значение `2` · Перечисление `OneShotRequest`

Запрос на остановку анимации подключен к порту "shot".

<a id="entry-33379c8c99c04a"></a>

### `ONE_SHOT_REQUEST_FADE_OUT`

Значение `3` · Перечисление `OneShotRequest`

Запрос на затухание анимации, подключенной к порту "shot".

<a id="entry-9b13c882a78d76"></a>

### `MIX_MODE_BLEND`

Значение `0` · Перечисление `MixMode`

Смешивает две анимации. См. также [AnimationNodeBlend2](type-AnimationNodeBlend2.md).

<a id="entry-31abe28f1ccf4e"></a>

### `MIX_MODE_ADD`

Значение `1` · Перечисление `MixMode`

Смешивает две анимации аддитивно. См. также [AnimationNodeAdd2](type-AnimationNodeAdd2.md).

## Дополнительные методы в дампе Windows

<a id="entry-153848e17a0475"></a>

### `set_fadein_time(time: float) → void`

Записывает значение свойства `fadein_time`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5ccdb03443c284"></a>

### `get_fadein_time() → float`

Возвращает значение свойства `fadein_time`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9907f8d20ab658"></a>

### `set_fadein_curve(curve: Curve) → void`

Записывает значение свойства `fadein_curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-08b1bfc537963e"></a>

### `get_fadein_curve() → Curve`

Возвращает значение свойства `fadein_curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9c4b58dc63909b"></a>

### `set_fadeout_time(time: float) → void`

Записывает значение свойства `fadeout_time`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b4cf8e90e297e8"></a>

### `get_fadeout_time() → float`

Возвращает значение свойства `fadeout_time`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8209b4be95b1da"></a>

### `set_fadeout_curve(curve: Curve) → void`

Записывает значение свойства `fadeout_curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f7806f7fc6cd58"></a>

### `get_fadeout_curve() → Curve`

Возвращает значение свойства `fadeout_curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-688de3f001ac07"></a>

### `set_break_loop_at_end(enable: bool) → void`

[animation_blend_tree.cpp, строка 558](../source/scene/5f60b407f682f6.html#f50)

Записывает значение свойства `break_loop_at_end`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-26dafeff3c314a"></a>

### `is_loop_broken_at_end() → bool`

[animation_blend_tree.cpp, строка 562](../source/scene/5f60b407f682f6.html#f51)

Возвращает значение свойства `break_loop_at_end`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0b8ddacb48ce45"></a>

### `set_abort_on_reset(enable: bool) → void`

[animation_blend_tree.cpp, строка 566](../source/scene/5f60b407f682f6.html#f52)

Записывает значение свойства `abort_on_reset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-75dc0485156a56"></a>

### `is_aborted_on_reset() → bool`

[animation_blend_tree.cpp, строка 570](../source/scene/5f60b407f682f6.html#f53)

Возвращает значение свойства `abort_on_reset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c39d0a25772c26"></a>

### `set_autorestart(active: bool) → void`

Записывает значение свойства `autorestart`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-670a8b0b05c296"></a>

### `has_autorestart() → bool`

Возвращает значение свойства `autorestart`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8a0368c9e86c83"></a>

### `set_autorestart_delay(time: float) → void`

Записывает значение свойства `autorestart_delay`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a1a1c143e8ae25"></a>

### `get_autorestart_delay() → float`

Возвращает значение свойства `autorestart_delay`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-494dade3d5b0b2"></a>

### `set_autorestart_random_delay(time: float) → void`

Записывает значение свойства `autorestart_random_delay`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2714bcb177eb12"></a>

### `get_autorestart_random_delay() → float`

Возвращает значение свойства `autorestart_random_delay`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c9f928b4f23421"></a>

### `set_mix_mode(mode: enum::AnimationNodeOneShot.MixMode) → void`

[animation_blend_tree.cpp, строка 550](../source/scene/5f60b407f682f6.html#f48)

Записывает значение свойства `mix_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-357a342411aaee"></a>

### `get_mix_mode() → enum::AnimationNodeOneShot.MixMode`

[animation_blend_tree.cpp, строка 554](../source/scene/5f60b407f682f6.html#f49)

Возвращает значение свойства `mix_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/animation/animation_blend_tree.cpp](../source/scene/5f60b407f682f6.html)
