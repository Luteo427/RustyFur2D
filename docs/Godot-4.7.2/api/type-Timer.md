# Timer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Timer.xml)

Обратный таймер.

Узел [Timer](type-Timer.md) — это таймер обратного отсчета, представляющий собой простейший способ обработки временной логики в движке. Когда таймер достигает конца своего `wait_time`, он испускает сигнал `timeout`.
После добавления таймера в дерево сцены его можно запустить вручную с помощью `start`. Узел таймера также запускается автоматически, если `autostart` имеет значение `true`.
Без большого количества кода узел таймера можно добавить и настроить в редакторе. Сигнал `timeout`, который он испускает, также можно подключить через панель сигналов в редакторе:


```
func _on_timer_timeout():
	print("Пора атаковать!")
```


**Примечание:** Чтобы создать одноразовый таймер без создания экземпляра узла, используйте `SceneTree.create_timer`.
**Примечание:** Таймеры зависят от `Engine.time_scale`, если только `ignore_time_scale` не имеет значения `true`. Чем выше временной масштаб, тем быстрее закончатся таймеры. Частота обработки таймера может зависеть от частоты кадров или `Engine.physics_ticks_per_second`.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [2D Dodge The Creeps Demo](https://godotengine.org/asset-library/asset/2712)

## Методы

<a id="entry-02218fc3d6c07d"></a>

### `is_stopped() → bool`

[timer.cpp, строка 156](../source/scene/efe13b96eb35bc.html#f13)

Модификаторы `const`

Возвращает `true`, если таймер остановлен или не запущен.

<a id="entry-33f780f93003ad"></a>

### `start(time_sec: float = -1) → void`

[timer.cpp, строка 119](../source/scene/efe13b96eb35bc.html#f7)

Запускает таймер или сбрасывает его, если он уже был запущен. Завершается сбоем, если таймер не находится внутри дерева сцены. Если `time_sec` больше `0`, это значение используется для `wait_time`.
**Примечание:** Этот метод не возобновляет приостановленный таймер. См. `paused`.

<a id="entry-9e81009e2a0a63"></a>

### `stop() → void`

[timer.cpp, строка 129](../source/scene/efe13b96eb35bc.html#f8)

Останавливает таймер. См. также `paused`. В отличие от `start`, этот метод можно безопасно вызывать, если таймер не находится внутри дерева сцены.
**Примечание:** Вызов `stop` не генерирует сигнал `timeout`, поскольку считается, что таймер не истёк. Если это необходимо, используйте `$Timer.timeout.emit()` после вызова `stop`, чтобы вручную сгенерировать сигнал.

## Свойства

<a id="entry-75572eaeede9e2"></a>

### `autostart`

Тип `bool` · Запись `set_autostart` · Чтение `has_autostart` · По умолчанию `false`

Если `true`, таймер запустится немедленно при входе в дерево сцены.
**Примечание:** После того, как таймер входит в дерево, это свойство автоматически устанавливается в `false`.
**Примечание:** Это свойство ничего не делает, когда таймер работает в редакторе.

<a id="entry-7e9410fa76f6fb"></a>

### `ignore_time_scale`

Тип `bool` · Запись `set_ignore_time_scale` · Чтение `is_ignoring_time_scale` · По умолчанию `false`

Если `true`, таймер проигнорирует `Engine.time_scale` и обновит значение реального прошедшего времени.

<a id="entry-8ebfd2c6c5c7db"></a>

### `one_shot`

Тип `bool` · Запись `set_one_shot` · Чтение `is_one_shot` · По умолчанию `false`

Если `true`, таймер остановится после достижения конца. В противном случае, как и по умолчанию, таймер автоматически перезапустится.

<a id="entry-2ac2b8c94a0a5b"></a>

### `paused`

Тип `bool` · Запись `set_paused` · Чтение `is_paused`

Если `true`, таймер приостанавливается. Приостановленный таймер не будет выполняться, пока это свойство не будет возвращено к значению `false`, даже при вызове `start`. См. также `stop`.

<a id="entry-6871a351910038"></a>

### `process_callback`

Тип `int` · Запись `set_timer_process_callback` · Чтение `get_timer_process_callback` · Перечисление `Timer.TimerProcessCallback` · По умолчанию `1`

Указывает, когда обновляется таймер во время основного цикла.

<a id="entry-c742051799631c"></a>

### `time_left`

Тип `float` · Чтение `get_time_left`

Оставшееся время таймера в секундах. Это всегда `0`, если таймер остановлен.
**Примечание:** Это свойство доступно только для чтения и не может быть изменено. Оно основано на `wait_time`.

<a id="entry-263fbadfe28a33"></a>

### `wait_time`

Тип `float` · Запись `set_wait_time` · Чтение `get_wait_time` · По умолчанию `1.0`

Время, необходимое для завершения таймера, в секундах. Это свойство также можно устанавливать каждый раз при вызове `start`.
**Примечание:** Таймеры могут обрабатываться только один раз на физический или процессный кадр (в зависимости от `process_callback`). Нестабильная частота кадров может привести к неравномерному завершению таймера, что особенно заметно, если время ожидания меньше примерно `0.05` секунд. Для очень коротких таймеров рекомендуется писать собственный код вместо использования узла [Timer](type-Timer.md). На таймеры также влияет `Engine.time_scale`.

## Сигналы

<a id="entry-a41707380bb32b"></a>

### `timeout()`

Издается, когда таймер достигает конца.

## Константы и перечисления

<a id="entry-49fa2ec5348fca"></a>

### `TIMER_PROCESS_PHYSICS`

Значение `0` · Перечисление `TimerProcessCallback`

Обновлять таймер каждый кадр физического процесса (см. `Node.NOTIFICATION_INTERNAL_PHYSICS_PROCESS`).

<a id="entry-7c40a3240e6b5d"></a>

### `TIMER_PROCESS_IDLE`

Значение `1` · Перечисление `TimerProcessCallback`

Обновлять таймер каждый обработанный (отрисованный) кадр (см. `Node.NOTIFICATION_INTERNAL_PROCESS`).

## Дополнительные методы в дампе Windows

<a id="entry-f8df514548eacc"></a>

### `set_wait_time(time_sec: float) → void`

[timer.cpp, строка 93](../source/scene/efe13b96eb35bc.html#f1)

Записывает значение свойства `wait_time`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-71438e86a9288c"></a>

### `get_wait_time() → float`

[timer.cpp, строка 99](../source/scene/efe13b96eb35bc.html#f2)

Возвращает значение свойства `wait_time`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-baa16054201a25"></a>

### `set_one_shot(enable: bool) → void`

[timer.cpp, строка 103](../source/scene/efe13b96eb35bc.html#f3)

Записывает значение свойства `one_shot`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dcd16b0a2f6999"></a>

### `is_one_shot() → bool`

[timer.cpp, строка 107](../source/scene/efe13b96eb35bc.html#f4)

Возвращает значение свойства `one_shot`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2c8c7641d85362"></a>

### `set_autostart(enable: bool) → void`

[timer.cpp, строка 111](../source/scene/efe13b96eb35bc.html#f5)

Записывает значение свойства `autostart`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-962b7a2bb3cba1"></a>

### `has_autostart() → bool`

[timer.cpp, строка 115](../source/scene/efe13b96eb35bc.html#f6)

Возвращает значение свойства `autostart`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-61c6f8b17ab5a1"></a>

### `set_paused(paused: bool) → void`

[timer.cpp, строка 135](../source/scene/efe13b96eb35bc.html#f9)

Записывает значение свойства `paused`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c31cfc6b81ebaa"></a>

### `is_paused() → bool`

[timer.cpp, строка 144](../source/scene/efe13b96eb35bc.html#f10)

Возвращает значение свойства `paused`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-53ffe3b935f73f"></a>

### `set_ignore_time_scale(ignore: bool) → void`

[timer.cpp, строка 148](../source/scene/efe13b96eb35bc.html#f11)

Записывает значение свойства `ignore_time_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-10a4115d43dfb5"></a>

### `is_ignoring_time_scale() → bool`

[timer.cpp, строка 152](../source/scene/efe13b96eb35bc.html#f12)

Возвращает значение свойства `ignore_time_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0c3dab6e3f16f7"></a>

### `get_time_left() → float`

[timer.cpp, строка 160](../source/scene/efe13b96eb35bc.html#f14)

Возвращает значение свойства `time_left`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e5fc4bd1475b01"></a>

### `set_timer_process_callback(callback: enum::Timer.TimerProcessCallback) → void`

[timer.cpp, строка 164](../source/scene/efe13b96eb35bc.html#f15)

Записывает значение свойства `process_callback`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7aeb3c387020b7"></a>

### `get_timer_process_callback() → enum::Timer.TimerProcessCallback`

[timer.cpp, строка 186](../source/scene/efe13b96eb35bc.html#f16)

Возвращает значение свойства `process_callback`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/main/timer.cpp](../source/scene/efe13b96eb35bc.html)
