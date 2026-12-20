# PropertyTweener

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Tweener](type-Tweener.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PropertyTweener.xml)

Интерполирует свойство [Object](type-Object.md) с течением времени.

[PropertyTweener](type-PropertyTweener.md) используется для интерполяции свойства в объекте. См. `Tween.tween_property` для получения дополнительной информации об использовании.
Tweener завершится автоматически, если целевой объект будет освобожден.
**Примечание:** `Tween.tween_property` — единственный правильный способ создания [PropertyTweener](type-PropertyTweener.md). Любой [PropertyTweener](type-PropertyTweener.md), созданный вручную, не будет работать правильно.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-282ea510bcb3ed"></a>

### `as_relative() → PropertyTweener`

[tween.cpp, строка 592](../source/scene/7c39ede9e3a256.html#f54)

При вызове окончательное значение будет использоваться как относительное значение.
**Пример:** Переместить узел на `100` пикселей вправо.



```gdscript
var tween = get_tree().create_tween()
tween.tween_property(self, "position", Vector2.RIGHT * 100, 1).as_relative()
```




```csharp
Tween tween = GetTree().CreateTween();
tween.TweenProperty(this, "position", Vector2.Right * 100.0f, 1.0f).AsRelative();
```

<a id="entry-230c6d08af41ef"></a>

### `from(value: Variant) → PropertyTweener`

[tween.cpp, строка 573](../source/scene/7c39ede9e3a256.html#f52)

Устанавливает пользовательское начальное значение для [PropertyTweener](type-PropertyTweener.md).
**Пример:** Переместить узел из позиции `(100, 100)` в `(200, 100)`.



```gdscript
var tween = get_tree().create_tween()
tween.tween_property(self, "position", Vector2(200, 100), 1).from(Vector2(100, 100))
```




```csharp
Tween tween = GetTree().CreateTween();
tween.TweenProperty(this, "position", new Vector2(200.0f, 100.0f), 1.0f).From(new Vector2(100.0f, 100.0f));
```

<a id="entry-5cd8cd9b9d4546"></a>

### `from_current() → PropertyTweener`

[tween.cpp, строка 587](../source/scene/7c39ede9e3a256.html#f53)

Заставляет [PropertyTweener](type-PropertyTweener.md) использовать текущее значение свойства (т.е. на момент создания этого [PropertyTweener](type-PropertyTweener.md)) в качестве отправной точки. Это эквивалентно использованию `from` с текущим значением. Эти два вызова сделают то же самое:



```gdscript
tween.tween_property(self, "position", Vector2(200, 100), 1).from(position)
tween.tween_property(self, "position", Vector2(200, 100), 1).from_current()
```




```csharp
tween.TweenProperty(this, "position", new Vector2(200.0f, 100.0f), 1.0f).From(Position);
tween.TweenProperty(this, "position", new Vector2(200.0f, 100.0f), 1.0f).FromCurrent();
```

<a id="entry-336ac1a4833ddf"></a>

### `set_custom_interpolator(interpolator_method: Callable) → PropertyTweener`

[tween.cpp, строка 607](../source/scene/7c39ede9e3a256.html#f57)

Позволяет интерполировать значение с помощью пользовательской функции смягчения. Предоставленный `interpolator_method` будет вызван со значением в диапазоне от `0.0` до `1.0` и, как ожидается, вернет значение в том же диапазоне (значения вне диапазона могут использоваться для превышения). Возвращаемое значение метода затем используется для интерполяции между начальным и конечным значением. Обратите внимание, что параметр, переданный методу, по-прежнему зависит от собственного смягчения tweener.



```gdscript
@export var curve: Curve

func _ready():
	var tween = create_tween()
	# Интерполируйте значение, используя пользовательскую кривую.
	tween.tween_property(self, "position:x", 300, 1).as_relative().set_custom_interpolator(tween_curve)

func tween_curve(v):
	return curve.sample_baked(v)
```




```csharp
[Export]
public Curve Curve { get; set; }

public override void _Ready()
{
	Tween tween = CreateTween();
	// Интерполируйте значение, используя пользовательскую кривую.
	Callable tweenCurveCallable = Callable.From<float, float>(TweenCurve);
	tween.TweenProperty(this, "position:x", 300.0f, 1.0f).AsRelative().SetCustomInterpolator(tweenCurveCallable);
}

private float TweenCurve(float value)
{
	return Curve.SampleBaked(value);
}
```

<a id="entry-6a592cd5b9d310"></a>

### `set_delay(delay: float) → PropertyTweener`

[tween.cpp, строка 612](../source/scene/7c39ede9e3a256.html#f58)

Устанавливает время в секундах, после которого [PropertyTweener](type-PropertyTweener.md) начнет интерполяцию. По умолчанию задержки нет.

<a id="entry-c7a3aad1ce6ca3"></a>

### `set_ease(ease: int) → PropertyTweener`

[tween.cpp, строка 602](../source/scene/7c39ede9e3a256.html#f56)

Аргумент `ease` · Перечисление `Tween.EaseType`

Устанавливает тип используемой плавности из `Tween.EaseType`. Если не установлено, плавность по умолчанию используется из [Tween](type-Tween.md), который содержит этот Tweener.

<a id="entry-d7d08490056698"></a>

### `set_trans(trans: int) → PropertyTweener`

[tween.cpp, строка 597](../source/scene/7c39ede9e3a256.html#f55)

Аргумент `trans` · Перечисление `Tween.TransitionType`

Задает тип используемого перехода из `Tween.TransitionType`. Если не задано, используется переход по умолчанию из [Tween](type-Tween.md), который содержит этот Tweener.

## Реализация в исходниках

- [scene/animation/tween.cpp](../source/scene/7c39ede9e3a256.html)
