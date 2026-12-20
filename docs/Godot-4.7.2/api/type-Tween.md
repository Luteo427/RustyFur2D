# Tween

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Tween.xml)

Легкий объект, используемый для универсальной анимации через скрипт с использованием [Tweener](type-Tweener.md).

Tween, в основном, полезны для анимаций, требующих интерполяции числового свойства по диапазону значений. Название *tween* происходит от *in-betweening*, техники анимации, при которой вы указываете *ключевые кадры*, а компьютер интерполирует кадры, которые появляются между ними. Анимация чего-либо с помощью [Tween](type-Tween.md) называется созданием промежуточных кадров.
[Tween](type-Tween.md) больше подходит, чем [AnimationPlayer](type-AnimationPlayer.md), для анимаций, где заранее неизвестны конечные значения. Например, интерполяцию динамически выбранного значения масштабирования камеры лучше всего осуществлять с помощью [Tween](type-Tween.md); сделать то же самое с помощью узла [AnimationPlayer](type-AnimationPlayer.md) будет сложно. Анимированные анимации также более легковесны, чем [AnimationPlayer](type-AnimationPlayer.md), поэтому они отлично подходят для простых анимаций или общих задач, не требующих визуальной настройки, предоставляемой редактором. Их можно использовать по принципу «запустил и забыл» для некоторой логики, которая обычно выполняется с помощью кода. Например, можно заставить что-то периодически стрелять, используя циклический [CallbackTweener](type-CallbackTweener.md) с задержкой.
[Tween](type-Tween.md) можно создать с помощью `SceneTree.create_tween` или `Node.create_tween`. [Tween](type-Tween.md)-ы, созданные вручную (т. е. с помощью `Tween.new()`), недействительны и не могут использоваться для значений tween.
Анимация перехода между кадрами создается путем добавления [Tweener](type-Tweener.md) к объекту [Tween](type-Tween.md) с помощью `tween_property`, `tween_interval`, `tween_callback` или `tween_method`:



```gdscript
var tween = get_tree().create_tween()
tween.tween_property($Sprite, "modulate", Color.RED, 1.0)
tween.tween_property($Sprite, "scale", Vector2(), 1.0)
tween.tween_callback($Sprite.queue_free)
```




```csharp
Tween tween = GetTree().CreateTween();
tween.TweenProperty(GetNode("Sprite"), "modulate", Colors.Red, 1.0f);
tween.TweenProperty(GetNode("Sprite"), "scale", Vector2.Zero, 1.0f);
tween.TweenCallback(Callable.From(GetNode("Sprite").QueueFree));
```



Эта последовательность заставит узел `$Sprite` стать красным, затем уменьшиться, прежде чем наконец вызвать `Node.queue_free` для освобождения спрайта. По умолчанию [Tweener](type-Tweener.md)-ы выполняются один за другим. Это поведение можно изменить с помощью `parallel` и `set_parallel`.
Когда [Tweener](type-Tweener.md) создается с помощью одного из методов `tween_*`, можно использовать цепочку вызовов методов для настройки свойств этого [Tweener](type-Tweener.md). Например, если вы хотите установить другой тип перехода в приведенном выше примере, вы можете использовать `set_trans`:



```gdscript
var tween = get_tree().create_tween()
tween.tween_property($Sprite, "modulate", Color.RED, 1.0).set_trans(Tween.TRANS_SINE)
tween.tween_property($Sprite, "scale", Vector2(), 1.0).set_trans(Tween.TRANS_BOUNCE)
tween.tween_callback($Sprite.queue_free)
```




```csharp
Tween tween = GetTree().CreateTween();
tween.TweenProperty(GetNode("Sprite"), "modulate", Colors.Red, 1.0f).SetTrans(Tween.TransitionType.Sine);
tween.TweenProperty(GetNode("Sprite"), "scale", Vector2.Zero, 1.0f).SetTrans(Tween.TransitionType.Bounce);
tween.TweenCallback(Callable.From(GetNode("Sprite").QueueFree));
```



Большинство методов [Tween](type-Tween.md) также можно объединить в цепочку подобным образом. В следующем примере [Tween](type-Tween.md) привязан к узлу работающего скрипта, а для его [Tweener](type-Tweener.md)-ы установлены в переход по умолчанию:



```gdscript
var tween = get_tree().create_tween().bind_node(self).set_trans(Tween.TRANS_ELASTIC)
tween.tween_property($Sprite, "modulate", Color.RED, 1.0)
tween.tween_property($Sprite, "scale", Vector2(), 1.0)
tween.tween_callback($Sprite.queue_free)
```




```csharp
var tween = GetTree().CreateTween().BindNode(this).SetTrans(Tween.TransitionType.Elastic);
tween.TweenProperty(GetNode("Sprite"), "modulate", Colors.Red, 1.0f);
tween.TweenProperty(GetNode("Sprite"), "scale", Vector2.Zero, 1.0f);
tween.TweenCallback(Callable.From(GetNode("Sprite").QueueFree));
```



Еще одно интересное применение [Tween](type-Tween.md)-ов — анимация произвольных наборов объектов:



```gdscript
var tween = create_tween()
for sprite in get_children():
	tween.tween_property(sprite, "position", Vector2(0, 0), 1.0)
```




```csharp
Tween tween = CreateTween();
foreach (Node sprite in GetChildren())
	tween.TweenProperty(sprite, "position", Vector2.Zero, 1.0f);
```



В приведенном выше примере все дочерние элементы узла перемещаются один за другим в позицию `(0, 0)`.
Следует избегать использования более одного [Tween](type-Tween.md) на одно свойство объекта. Если два или более tweens одновременно анимируют одно свойство, то последний созданный tween будет иметь приоритет и назначит окончательное значение. Если вы хотите прервать и возобновить анимацию, рассмотрите возможность назначения [Tween](type-Tween.md) переменной:



```gdscript
var tween
func animate():
	if tween:
		tween.kill() # Отменить предыдущую анимацию.
	tween = create_tween()
```




```csharp
private Tween _tween;

public void Animate()
{
	if (_tween != null)
		_tween.Kill(); // Отменить предыдущую анимацию.
	_tween = CreateTween();
}
```



Некоторые [Tweener](type-Tweener.md)-ы используют переходы и замедления. Первый принимает константу `TransitionType` и определяет способ обработки времени анимации (см. [easings.net](https://easings.net/) для некоторых примеров). Второй принимает константу `EaseType` и управляет тем, где `trans_type` применяется к интерполяции (в начале, в конце или в обоих случаях). Если вы не знаете, какой переход и замедление выбрать, вы можете попробовать разные константы `TransitionType` с `EASE_IN_OUT` и использовать ту, которая выглядит лучше всего.
[Шпаргалка по типам анимации и переходов](https://raw.githubusercontent.com/godotengine/godot-docs/master/img/tween_cheatsheet.webp)
**Примечание:** Tween-ы не предназначены для повторного использования, и попытка сделать это приводит к непредсказуемому поведению. Создавайте новый Tween для каждой анимации и каждый раз, когда вы воспроизводите анимацию с самого начала. Помните, что Tween-ы запускаются немедленно, поэтому создавайте Tween только тогда, когда хотите начать анимацию.
**Примечание:** Анимация обрабатывается после всех узлов в текущем кадре, т.е. метод узла `Node._process` будет вызван до анимации (или `Node._physics_process` в зависимости от значения, переданного в `set_process_mode`).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-60208b6477550a"></a>

### `bind_node(node: Node) → Tween`

[tween.cpp, строка 238](../source/scene/7c39ede9e3a256.html#f23)

Связывает этот [Tween](type-Tween.md) с заданным `node`. [Tween](type-Tween.md) обрабатываются непосредственно [SceneTree](type-SceneTree.md), поэтому они запускаются независимо от анимированных узлов. Когда вы связываете [Node](type-Node.md) с [Tween](type-Tween.md), [Tween](type-Tween.md) остановит анимацию, когда объект не находится внутри дерева, и [Tween](type-Tween.md) будет автоматически завершен, когда связанный объект будет освобожден. Также `TWEEN_PAUSE_BOUND` сделает поведение паузы зависимым от связанного узла.
Для более короткого способа создания и привязки [Tween](type-Tween.md) вы можете использовать `Node.create_tween`.

<a id="entry-8fcece7e0cc04b"></a>

### `chain() → Tween`

[tween.cpp, строка 320](../source/scene/7c39ede9e3a256.html#f39)

Используется для связывания двух [Tweener](type-Tweener.md) после вызова `set_parallel` с `true`.



```gdscript
var tween = create_tween().set_parallel(true)
tween.tween_property(...)
tween.tween_property(...) # Будет работать параллельно с предыдущим.
tween.chain().tween_property(...) # Будет запущен после завершения двух вышеуказанных действий.
```




```csharp
Tween tween = CreateTween().SetParallel(true);
tween.TweenProperty(...);
tween.TweenProperty(...); // Будет работать параллельно с предыдущим.
tween.Chain().TweenProperty(...); // Будет запущен после завершения двух вышеуказанных действий.
```

<a id="entry-b9cff737a84a9e"></a>

### `custom_step(delta: float) → bool`

[tween.cpp, строка 325](../source/scene/7c39ede9e3a256.html#f40)

Обрабатывает [Tween](type-Tween.md) по заданному значению `delta` в секундах. Это в основном полезно для ручного управления, когда [Tween](type-Tween.md) приостановлен. Его также можно использовать для немедленного завершения анимации [Tween](type-Tween.md), установив `delta` больше, чем вся продолжительность анимации [Tween](type-Tween.md).
Возвращает `true`, если [Tween](type-Tween.md) все еще имеет [Tweener](type-Tweener.md), которые не были завершены.

<a id="entry-cda5da8b0989c1"></a>

### `get_loops_left() → int`

[tween.cpp, строка 284](../source/scene/7c39ede9e3a256.html#f32)

Модификаторы `const`

Возвращает количество оставшихся циклов для этого [Tween](type-Tween.md) (см. `set_loops`). Возвращаемое значение `-1` указывает на бесконечно зацикленный [Tween](type-Tween.md), а возвращаемое значение `0` указывает на то, что [Tween](type-Tween.md) уже завершен.

<a id="entry-642499390f7214"></a>

### `get_total_elapsed_time() → float`

Модификаторы `const`

Возвращает общее время в секундах, в течение которого [Tween](type-Tween.md) анимировался (т. е. время с момента начала, не считая пауз и т. д.). На время влияет `set_speed_scale`, а `stop` сбросит его до `0`.
**Примечание:** Поскольку это происходит из-за накопления кадровых дельт, время, возвращаемое после того, как [Tween](type-Tween.md) завершил анимацию, будет немного больше фактической длительности [Tween](type-Tween.md).

<a id="entry-6c9701d5233fe9"></a>

### `has_tweeners() → bool`

[tween.cpp, строка 221](../source/scene/7c39ede9e3a256.html#f19)

Модификаторы `const`

Возвращает `true`, если в [Tween](type-Tween.md) был добавлен хотя бы один [Tweener](type-Tweener.md) и [Tween](type-Tween.md) действителен. Полезно, когда твинеры добавляются динамически, и твин может оказаться пустым. Уничтожение пустого твина до его запуска предотвратит ошибки.

<a id="entry-2ac34a0118677e"></a>

### `interpolate_value(initial_value: Variant, delta_value: Variant, elapsed_time: float, duration: float, trans_type: int, ease_type: int) → Variant`

Модификаторы `static`

Аргумент `trans_type` · Перечисление `Tween.TransitionType`

Аргумент `ease_type` · Перечисление `Tween.EaseType`

Этот метод можно использовать для ручной интерполяции значения, когда вы не хотите, чтобы [Tween](type-Tween.md) выполнял анимацию за вас. Он похож на `@GlobalScope.lerp`, но с поддержкой настраиваемого перехода и смягчения.
`initial_value` — начальное значение интерполяции.
`delta_value` — изменение значения при интерполяции, т. е. оно равно `final_value - initial_value`.
`elapsed_time` — время в секундах, прошедшее после начала интерполяции, и оно используется для управления положением интерполяции. Например, когда оно равно половине `duration`, интерполированное значение будет находиться посередине между начальным и конечным значениями. Это значение также может быть больше `duration` или меньше 0, что приведет к экстраполяции значения.
`duration` — общее время интерполяции.
**Примечание:** Если `duration` равен `0`, метод всегда будет возвращать конечное значение, независимо от предоставленного `elapsed_time`.

<a id="entry-d75c82f3977afc"></a>

### `is_running() → bool`

[tween.cpp, строка 225](../source/scene/7c39ede9e3a256.html#f20)

Возвращает, выполняется ли в данный момент [Tween](type-Tween.md), т.е. не приостановлен ли он и не завершен ли.

<a id="entry-ebb3dc3bccb2fd"></a>

### `is_valid() → bool`

[tween.cpp, строка 229](../source/scene/7c39ede9e3a256.html#f21)

Возвращает, является ли [Tween](type-Tween.md) допустимым. Допустимый [Tween](type-Tween.md) — это [Tween](type-Tween.md), содержащийся в дереве сцены (т. е. массив из `SceneTree.get_processed_tweens` будет содержать этот [Tween](type-Tween.md)). [Tween](type-Tween.md) может стать недопустимым после завершения tween, уничтожения или при создании с помощью `Tween.new()`. Недопустимые [Tween](type-Tween.md) не могут иметь добавленных [Tweener](type-Tweener.md).

<a id="entry-ab6de51bda0795"></a>

### `kill() → void`

[tween.cpp, строка 210](../source/scene/7c39ede9e3a256.html#f18)

Прерывает все операции по созданию промежуточных кадров и делает [Tween](type-Tween.md) недействительным.

<a id="entry-60375b4722e0e3"></a>

### `parallel() → Tween`

[tween.cpp, строка 315](../source/scene/7c39ede9e3a256.html#f38)

Заставляет следующий [Tweener](type-Tweener.md) работать параллельно предыдущему.



```gdscript
var tween = create_tween()
tween.tween_property(...)
tween.parallel().tween_property(...)
tween.parallel().tween_property(...)
```




```csharp
Tween tween = CreateTween();
tween.TweenProperty(...);
tween.Parallel().TweenProperty(...);
tween.Parallel().TweenProperty(...);
```



Все [Tween](type-Tween.md)-ы в примере будут запущены одновременно.
Вы можете сделать [Tween](type-Tween.md) параллельным по умолчанию, используя `set_parallel`.

<a id="entry-2888aca4bc8319"></a>

### `pause() → void`

[tween.cpp, строка 200](../source/scene/7c39ede9e3a256.html#f16)

Приостанавливает tween. Анимацию можно возобновить с помощью `play`.
**Примечание:** Если Tween приостановлен и не привязан ни к одному узлу, он будет существовать бесконечно, пока не будет запущен вручную или не станет недействительным. Если вы потеряете ссылку на такой Tween, вы можете восстановить его с помощью `SceneTree.get_processed_tweens`.

<a id="entry-bf90c9786b6b9f"></a>

### `play() → void`

[tween.cpp, строка 204](../source/scene/7c39ede9e3a256.html#f17)

Возобновляет приостановленный или остановленный [Tween](type-Tween.md).

<a id="entry-95eb4de3a03333"></a>

### `set_ease(ease: int) → Tween`

[tween.cpp, строка 306](../source/scene/7c39ede9e3a256.html#f36)

Аргумент `ease` · Перечисление `Tween.EaseType`

Устанавливает тип плавности по умолчанию для [PropertyTweener](type-PropertyTweener.md) и [MethodTweener](type-MethodTweener.md), добавленных после этого метода.
Перед вызовом этого метода тип плавности по умолчанию — `EASE_IN_OUT`.



```gdscript
var tween = create_tween()
tween.tween_property(self, "position", Vector2(300, 0), 0.5) # Использует EASE_IN_OUT.
tween.set_ease(Tween.EASE_IN)
tween.tween_property(self, "rotation_degrees", 45.0, 0.5) # Использует EASE_IN.
```




```csharp
Tween tween = CreateTween();
tween.TweenProperty(this, "position", new Vector2(300, 0), 0.5); // Использует EaseType.InOut.
tween.SetEase(Tween.EaseType.In);
tween.TweenProperty(this, "rotation_degrees", 45.0, 0.5); // Использует EaseType.In.
```

<a id="entry-63ea1de530b306"></a>

### `set_ignore_time_scale(ignore: bool = true) → Tween`

[tween.cpp, строка 264](../source/scene/7c39ede9e3a256.html#f28)

Если `ignore` равен `true`, твин будет игнорировать `Engine.time_scale` и обновляться с реальным, прошедшим временем. Это влияет на все [Tweener](type-Tweener.md) и их задержки. Значение по умолчанию — `false`.

<a id="entry-4390a0cf119305"></a>

### `set_loops(loops: int = 0) → Tween`

[tween.cpp, строка 279](../source/scene/7c39ede9e3a256.html#f31)

Устанавливает количество повторений последовательности tween, т. е. `set_loops(2)` запустит анимацию дважды.
Вызов этого метода без аргументов заставит [Tween](type-Tween.md) работать бесконечно, пока он не будет убит с помощью `kill`, связанный узел [Tween](type-Tween.md) не будет освобожден или все анимированные объекты не будут освобождены (что делает дальнейшую анимацию невозможной).
**Предупреждение:** Обязательно всегда добавляйте некоторую длительность/задержку при использовании бесконечных циклов. Чтобы предотвратить зависание игры, циклические анимации с нулевой длительностью (например, один [CallbackTweener](type-CallbackTweener.md) без задержки) останавливаются после небольшого количества циклов, что может привести к неожиданным результатам. Если время жизни [Tween](type-Tween.md) зависит от какого-либо узла, всегда используйте `bind_node`.

<a id="entry-698290152df8be"></a>

### `set_parallel(parallel: bool = true) → Tween`

[tween.cpp, строка 273](../source/scene/7c39ede9e3a256.html#f30)

Если `parallel` равен `true`, то [Tweener](type-Tweener.md), добавленный после этого метода, по умолчанию будет выполняться одновременно, а не последовательно.
**Примечание:** Как и в случае с `parallel`, tweener, добавленный непосредственно перед этим методом, также будет частью параллельного шага.


```
tween.tween_property(self, "position", Vector2(300, 0), 0.5)
tween.set_parallel()
tween.tween_property(self, "modulate", Color.GREEN, 0.5) # Работает вместе с позиционным твином.
```

<a id="entry-5dfd2d9a7ccce3"></a>

### `set_pause_mode(mode: int) → Tween`

[tween.cpp, строка 255](../source/scene/7c39ede9e3a256.html#f26)

Аргумент `mode` · Перечисление `Tween.TweenPauseMode`

Определяет поведение [Tween](type-Tween.md), когда [SceneTree](type-SceneTree.md) приостановлен.
Значение по умолчанию — `TWEEN_PAUSE_BOUND`.

<a id="entry-81d58f797e8819"></a>

### `set_process_mode(mode: int) → Tween`

[tween.cpp, строка 246](../source/scene/7c39ede9e3a256.html#f24)

Аргумент `mode` · Перечисление `Tween.TweenProcessMode`

Определяет, должен ли [Tween](type-Tween.md) запускаться после кадров процесса (см. `Node._process`) или кадров физики (см. `Node._physics_process`).
Значение по умолчанию — `TWEEN_PROCESS_IDLE`.

<a id="entry-54ed9f75f2eedc"></a>

### `set_speed_scale(speed: float) → Tween`

[tween.cpp, строка 292](../source/scene/7c39ede9e3a256.html#f33)

Масштабирует скорость tweening. Это влияет на все [Tweener](type-Tweener.md) и их задержки.

<a id="entry-1a6158d72c5ce5"></a>

### `set_trans(trans: int) → Tween`

[tween.cpp, строка 297](../source/scene/7c39ede9e3a256.html#f34)

Аргумент `trans` · Перечисление `Tween.TransitionType`

Устанавливает тип перехода по умолчанию для [PropertyTweener](type-PropertyTweener.md) и [MethodTweener](type-MethodTweener.md), добавленных после этого метода.
Перед вызовом этого метода тип перехода по умолчанию — `TRANS_LINEAR`.


```
var tween = create_tween()
tween.tween_property(self, "position", Vector2(300, 0), 0.5) # Использует TRANS_LINEAR.
tween.set_trans(Tween.TRANS_SINE)
tween.tween_property(self, "rotation_degrees", 45.0, 0.5) # Использует TRANS_SINE.
```

<a id="entry-9e81009e2a0a63"></a>

### `stop() → void`

[tween.cpp, строка 196](../source/scene/7c39ede9e3a256.html#f15)

Останавливает tweening и сбрасывает [Tween](type-Tween.md) в его начальное состояние. Это не удалит никакие добавленные [Tweener](type-Tweener.md).
**Примечание:** Это *не* сбрасывает цели [PropertyTweener](type-PropertyTweener.md) к их значениям, когда [Tween](type-Tween.md) был запущен впервые.


```
var tween = create_tween()

# Будет изменяться от 0 до 500 за 1 секунду.
position.x = 0.0
tween.tween_property(self, "position:x", 500, 1.0)

# Когда таймер закончит отсчет, будет (примерно) 250.
await get_tree().create_timer(0.5).timeout

# Теперь будет двигаться от (примерно) 250 до 500 за 1 секунду,
# таким образом, с половинной скоростью, чем раньше.
tween.stop()
tween.play()
```


**Примечание:** Если Tween остановлен и не привязан ни к одному узлу, он будет существовать бесконечно, пока не будет запущен вручную или не станет недействительным. Если вы потеряете ссылку на такой Tween, вы можете восстановить его с помощью `SceneTree.get_processed_tweens`.

<a id="entry-beba1bdbd73168"></a>

### `tween_await(signal: Signal) → AwaitTweener`

[tween.cpp, строка 174](../source/scene/7c39ede9e3a256.html#f13)

Создаёт и добавляет [AwaitTweener](type-AwaitTweener.md). Этот метод можно использовать для ожидания сигнала и создания асинхронных анимаций или кат-сцен.
Анимация не перейдёт к следующему шагу, пока не будет испущен ожидаемый сигнал или соединение не станет недействительным (например, в результате освобождения целевого объекта). Если вы знаете, что сигнал может не испуститься, используйте `AwaitTweener.set_timeout`.
**Примечание:** Ожидаемый сигнал должен испускаться во время шага, когда [AwaitTweener](type-AwaitTweener.md) активен.
**Пример:** Объект запускает себя и взрывается при столкновении или через 4 секунды.


```
var tween = create_tween()
tween.tween_callback(launch)
tween.tween_await(collided).set_timeout(4.0)
tween.tween_callback(explode)
```


**Пример:** Персонаж идёт к определённой точке, говорит несколько фраз и возвращается назад, когда игрок закрывает окно сообщения.


```
var tween = create_tween()
tween.tween_callback(walk_to.bind(600.0))
tween.tween_await(destination_reached)
tween.tween_callback(say_dialogue.bind("Good day, sir!"))
tween.tween_await(dialogue_closed)
tween.tween_callback(walk_to.bind(0.0))
```


**Примечание:** Если вы ожидаете сигнал от обратного вызова, вызванного в том же [Tween](type-Tween.md), убедитесь, что сигнал испускается *после* начала ожидания. Если это невозможно гарантировать, вы можете ожидать и испускать сигнал на одном шаге:


```
var tween = create_tween()
tween.tween_await(signal)
tween.parallel().tween_callback(method_that_emits_signal)
```

<a id="entry-6be9713f8a680a"></a>

### `tween_callback(callback: Callable) → CallbackTweener`

[tween.cpp, строка 132](../source/scene/7c39ede9e3a256.html#f10)

Создает и добавляет [CallbackTweener](type-CallbackTweener.md). Этот метод можно использовать для вызова произвольного метода в любом объекте. Используйте `Callable.bind` для привязки дополнительных аргументов для вызова.
**Пример:** Объект, который продолжает стрелять каждую секунду:



```gdscript
var tween = get_tree().create_tween().set_loops()
tween.tween_callback(shoot).set_delay(1.0)
```




```csharp
Tween tween = GetTree().CreateTween().SetLoops();
tween.TweenCallback(Callable.From(Shoot)).SetDelay(1.0f);
```



**Пример:** Окрашиваем спрайт в красный, а затем в синий цвет с задержкой в 2 секунды:



```gdscript
var tween = get_tree().create_tween()
tween.tween_callback($Sprite.set_modulate.bind(Color.RED)).set_delay(2)
tween.tween_callback($Sprite.set_modulate.bind(Color.BLUE)).set_delay(2)
```




```csharp
Tween tween = GetTree().CreateTween();
Sprite2D sprite = GetNode<Sprite2D>("Sprite");
tween.TweenCallback(Callable.From(() => sprite.Modulate = Colors.Red)).SetDelay(2.0f);
tween.TweenCallback(Callable.From(() => sprite.Modulate = Colors.Blue)).SetDelay(2.0f);
```

<a id="entry-d9d9ccdc611567"></a>

### `tween_interval(time: float) → IntervalTweener`

[tween.cpp, строка 123](../source/scene/7c39ede9e3a256.html#f9)

Создает и добавляет [IntervalTweener](type-IntervalTweener.md). Этот метод можно использовать для создания задержек в анимации tween, как альтернативу использованию задержки в других [Tween](type-Tween.md) или когда нет анимации (в этом случае [Tween](type-Tween.md) действует как таймер). `time` — это длина интервала в секундах.
**Пример:** Создание интервала при выполнении кода:



```gdscript
# ... какой-то код
await create_tween().tween_interval(2).finished
# ... больше кода
```




```csharp
// ... какой-то код
await ToSignal(CreateTween().TweenInterval(2.0f), Tween.SignalName.Finished);
// ... больше кода
```



**Пример:** Создание объекта, который движется вперед и назад и прыгает каждые несколько секунд:



```gdscript
var tween = create_tween().set_loops()
tween.tween_property($Sprite, "position:x", 200.0, 1.0).as_relative()
tween.tween_callback(jump)
tween.tween_interval(2)
tween.tween_property($Sprite, "position:x", -200.0, 1.0).as_relative()
tween.tween_callback(jump)
tween.tween_interval(2)
```




```csharp
Tween tween = CreateTween().SetLoops();
tween.TweenProperty(GetNode("Sprite"), "position:x", 200.0f, 1.0f).AsRelative();
tween.TweenCallback(Callable.From(Jump));
tween.TweenInterval(2.0f);
tween.TweenProperty(GetNode("Sprite"), "position:x", -200.0f, 1.0f).AsRelative();
tween.TweenCallback(Callable.From(Jump));
tween.TweenInterval(2.0f);
```

<a id="entry-2e5aef04354b23"></a>

### `tween_method(method: Callable, from: Variant, to: Variant, duration: float) → MethodTweener`

[tween.cpp, строка 141](../source/scene/7c39ede9e3a256.html#f11)

Создает и добавляет [MethodTweener](type-MethodTweener.md). Этот метод похож на комбинацию `tween_callback` и `tween_property`. Он вызывает метод с течением времени с tween-значением, предоставленным в качестве аргумента. Значение tween-значение между `from` и `to` в течение времени, указанного `duration` в секундах. Используйте `Callable.bind`, чтобы привязать дополнительные аргументы для вызова. Вы можете использовать `MethodTweener.set_ease` и `MethodTweener.set_trans`, чтобы настроить смягчение и переход значения или `MethodTweener.set_delay`, чтобы задержать tween-значение.
**Пример:** Заставить 3D-объект смотреть из одной точки в другую:



```gdscript
var tween = create_tween()
tween.tween_method(look_at.bind(Vector3.UP), Vector3(-1, 0, -1), Vector3(1, 0, -1), 1.0) # Метод look_at() принимает вектор в качестве второго аргумента.
```




```csharp
Tween tween = CreateTween();
tween.TweenMethod(Callable.From((Vector3 target) => LookAt(target, Vector3.Up)), new Vector3(-1.0f, 0.0f, -1.0f), new Vector3(1.0f, 0.0f, -1.0f), 1.0f); // Используйте лямбда-выражения для привязки дополнительных аргументов к вызову.
```



**Пример:** Установка текста [Label](type-Label.md) с использованием промежуточного метода и после задержки:



```gdscript
func _ready():
	var tween = create_tween()
	tween.tween_method(set_label_text, 0, 10, 1.0).set_delay(1.0)

func set_label_text(value: int):
	$Label.text = "Counting " + str(value)
```




```csharp
public override void _Ready()
{
	base._Ready();

	Tween tween = CreateTween();
	tween.TweenMethod(Callable.From<int>(SetLabelText), 0.0f, 10.0f, 1.0f).SetDelay(1.0f);
}

private void SetLabelText(int value)
{
	GetNode<Label>("Label").Text = $"Counting {value}";
}
```

<a id="entry-d9a1f70301c2a7"></a>

### `tween_property(object: Object, property: NodePath, final_val: Variant, duration: float) → PropertyTweener`

[tween.cpp, строка 100](../source/scene/7c39ede9e3a256.html#f8)

Создает и добавляет [PropertyTweener](type-PropertyTweener.md). Этот метод делает промежуток между `property` `object` между начальным значением и `final_val` в течение промежутка времени, равного `duration` в секундах. Начальным значением по умолчанию является значение свойства в момент начала промежуточного твина [PropertyTweener](type-PropertyTweener.md).



```gdscript
var tween = create_tween()
tween.tween_property($Sprite, "position", Vector2(100, 200), 1.0)
tween.tween_property($Sprite, "position", Vector2(200, 300), 1.0)
```




```csharp
Tween tween = CreateTween();
tween.TweenProperty(GetNode("Sprite"), "position", new Vector2(100.0f, 200.0f), 1.0f);
tween.TweenProperty(GetNode("Sprite"), "position", new Vector2(200.0f, 300.0f), 1.0f);
```



переместит спрайт в позицию (100, 200), а затем в (200, 300). Если вы используете `PropertyTweener.from` или `PropertyTweener.from_current`, начальная позиция будет перезаписана заданным значением. Смотрите другие методы в [PropertyTweener](type-PropertyTweener.md), чтобы увидеть, как можно дополнительно настроить анимацию.
**Примечание:** Вы можете найти правильное имя свойства, наведя курсор на свойство в Инспекторе. Вы также можете указать компоненты свойства напрямую, используя `"property:component"` (например, `position:x`), где это будет применяться только к этому конкретному компоненту.
**Пример:** Перемещение объекта дважды из одной и той же позиции с разными типами перехода:



```gdscript
var tween = create_tween()
tween.tween_property($Sprite, "position", Vector2.RIGHT * 300, 1.0).as_relative().set_trans(Tween.TRANS_SINE)
tween.tween_property($Sprite, "position", Vector2.RIGHT * 300, 1.0).as_relative().from_current().set_trans(Tween.TRANS_EXPO)
```




```csharp
Tween tween = CreateTween();
tween.TweenProperty(GetNode("Sprite"), "position", Vector2.Right * 300.0f, 1.0f).AsRelative().SetTrans(Tween.TransitionType.Sine);
tween.TweenProperty(GetNode("Sprite"), "position", Vector2.Right * 300.0f, 1.0f).AsRelative().FromCurrent().SetTrans(Tween.TransitionType.Expo);
```

<a id="entry-00d83460371c19"></a>

### `tween_subtween(subtween: Tween) → SubtweenTweener`

[tween.cpp, строка 154](../source/scene/7c39ede9e3a256.html#f12)

Создает и добавляет [SubtweenTweener](type-SubtweenTweener.md). Этот метод можно использовать для вложения `subtween` в этот [Tween](type-Tween.md), что позволяет создавать более сложные и компонуемые последовательности.


```
# Subtween вращает объект.
var subtween = create_tween()
subtween.tween_property(self, "rotation_degrees", 45.0, 1.0)
subtween.tween_property(self, "rotation_degrees", 0.0, 1.0)

# Родительский tween выполнит subtween как один из своих шагов.
var tween = create_tween()
tween.tween_property(self, "position:x", 500, 3.0)
tween.tween_subtween(subtween)
tween.tween_property(self, "position:x", 300, 2.0)
```


**Примечание:** Методы `pause`, `stop` и `set_loops` могут привести к тому, что родительский [Tween](type-Tween.md) застрянет на шаге subtween; для получения дополнительной информации см. документацию по этим методам.
**Примечание:** Режимы паузы и обработки, установленные `set_pause_mode` и `set_process_mode` в `subtween`, будут переопределены настройками родительского [Tween](type-Tween.md).

## Сигналы

<a id="entry-a96f4e23d371dd"></a>

### `finished()`

Срабатывает, когда [Tween](type-Tween.md) завершил все промежуточные кадры. Никогда не срабатывает, когда [Tween](type-Tween.md) установлен на бесконечный цикл (см. `set_loops`).

<a id="entry-7912c576f08ea9"></a>

### `loop_finished(loop_count: int)`

Срабатывает при завершении полного цикла (см. `set_loops`), предоставляя индекс цикла. Этот сигнал не срабатывает после последнего цикла, вместо этого используйте `finished` для этого случая.

<a id="entry-c44eb581cf154b"></a>

### `step_finished(idx: int)`

Срабатывает, когда один шаг [Tween](type-Tween.md) завершен, предоставляя индекс шага. Один шаг — это либо один [Tweener](type-Tweener.md), либо группа [Tweener](type-Tweener.md), работающих параллельно.

## Константы и перечисления

<a id="entry-5f4b59af619d34"></a>

### `TWEEN_PROCESS_PHYSICS`

Значение `0` · Перечисление `TweenProcessMode`

[Tween](type-Tween.md) обновляется после каждого физического кадра (см. `Node._physics_process`).

<a id="entry-ba25afb4504b90"></a>

### `TWEEN_PROCESS_IDLE`

Значение `1` · Перечисление `TweenProcessMode`

[Tween](type-Tween.md) обновляется после каждого кадра процесса (см. `Node._process`).

<a id="entry-cbcf26089eca73"></a>

### `TWEEN_PAUSE_BOUND`

Значение `0` · Перечисление `TweenPauseMode`

Если [Tween](type-Tween.md) имеет связанный узел, то он будет обрабатываться, когда этот узел тоже может обрабатываться (см. `Node.process_mode`). В противном случае это то же самое, что и `TWEEN_PAUSE_STOP`.

<a id="entry-4c2f79088b0b9a"></a>

### `TWEEN_PAUSE_STOP`

Значение `1` · Перечисление `TweenPauseMode`

Если [SceneTree](type-SceneTree.md) приостановлен, [Tween](type-Tween.md) также будет приостановлен.

<a id="entry-081d78b353b25b"></a>

### `TWEEN_PAUSE_PROCESS`

Значение `2` · Перечисление `TweenPauseMode`

[Tween](type-Tween.md) будет обрабатываться независимо от того, приостановлено ли [SceneTree](type-SceneTree.md).

<a id="entry-2d3ba1dcf14b6b"></a>

### `TRANS_LINEAR`

Значение `0` · Перечисление `TransitionType`

Анимация интерполируется линейно.

<a id="entry-7b968129e7c162"></a>

### `TRANS_SINE`

Значение `1` · Перечисление `TransitionType`

Анимация интерполируется с использованием синусоидальной функции.

<a id="entry-b63143dbddabbe"></a>

### `TRANS_QUINT`

Значение `2` · Перечисление `TransitionType`

Анимация интерполируется с помощью функции пятой степени.

<a id="entry-bf19f38c37d480"></a>

### `TRANS_QUART`

Значение `3` · Перечисление `TransitionType`

Анимация интерполируется с помощью функции четвертой степени.

<a id="entry-7f705e7139226f"></a>

### `TRANS_QUAD`

Значение `4` · Перечисление `TransitionType`

Анимация интерполируется с помощью квадратичной (в степени 2) функции.

<a id="entry-8aee68e9706483"></a>

### `TRANS_EXPO`

Значение `5` · Перечисление `TransitionType`

Анимация интерполируется с помощью экспоненциальной (в степени x) функции.

<a id="entry-ff97d8473353a1"></a>

### `TRANS_ELASTIC`

Значение `6` · Перечисление `TransitionType`

Анимация интерполирована с эластичностью, покачиваясь по краям.

<a id="entry-d524db7038d8b4"></a>

### `TRANS_CUBIC`

Значение `7` · Перечисление `TransitionType`

Анимация интерполируется с помощью кубической (в степени 3) функции.

<a id="entry-d5d30abd3c4422"></a>

### `TRANS_CIRC`

Значение `8` · Перечисление `TransitionType`

Анимация интерполируется с помощью функции, использующей квадратные корни.

<a id="entry-c3edf6ca005764"></a>

### `TRANS_BOUNCE`

Значение `9` · Перечисление `TransitionType`

Анимация интерполируется путем подпрыгивания в конце.

<a id="entry-da7b4437235019"></a>

### `TRANS_BACK`

Значение `10` · Перечисление `TransitionType`

Анимация интерполируется с отходом назад на концах.

<a id="entry-f48142589dc7fe"></a>

### `TRANS_SPRING`

Значение `11` · Перечисление `TransitionType`

Анимация к концу интерполируется подобно пружине.

<a id="entry-450176e3b2b225"></a>

### `EASE_IN`

Значение `0` · Перечисление `EaseType`

Интерполяция начинается медленно и ускоряется к концу.

<a id="entry-4ebee3c06464e8"></a>

### `EASE_OUT`

Значение `1` · Перечисление `EaseType`

Интерполяция начинается быстро и замедляется к концу.

<a id="entry-00de273ca7d862"></a>

### `EASE_IN_OUT`

Значение `2` · Перечисление `EaseType`

Комбинация `EASE_IN` и `EASE_OUT`. Интерполяция самая медленная на обоих концах.

<a id="entry-c3c0010efe7d73"></a>

### `EASE_OUT_IN`

Значение `3` · Перечисление `EaseType`

Комбинация `EASE_IN` и `EASE_OUT`. Интерполяция выполняется быстрее всего на обоих концах.

## Реализация в исходниках

- [scene/animation/tween.cpp](../source/scene/7c39ede9e3a256.html)
