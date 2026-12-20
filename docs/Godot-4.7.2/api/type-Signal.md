# Signal

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Signal.xml)

Встроенный тип, представляющий сигнал [Object](type-Object.md).

[Signal](type-Signal.md) — это встроенный тип [Variant](type-Variant.md), который представляет сигнал экземпляра [Object](type-Object.md). Как и все типы [Variant](type-Variant.md), он может храниться в переменных и передаваться в функции. Сигналы позволяют всем подключенным [Callable](type-Callable.md) (и соответственно, их соответствующим объектам) прослушивать и реагировать на события, не ссылаясь напрямую друг на друга. Это сохраняет код гибким и простым в управлении. Вы можете проверить, имеет ли [Object](type-Object.md) заданное имя сигнала, используя `Object.has_signal`.
В GDScript сигналы можно объявлять с помощью ключевого слова `signal`. В C# вы можете использовать атрибут `[Signal](type-Signal.md)` для делегата.



```gdscript
signal attacked

# Могут быть объявлены дополнительные аргументы.
# Эти аргументы должны быть переданы при отправке сигнала.
signal item_dropped(item_name, amount)
```




```csharp
[Signal]
delegate void AttackedEventHandler();

// Могут быть объявлены дополнительные аргументы.
// Эти аргументы должны быть переданы при отправке сигнала.
[Signal]
delegate void ItemDroppedEventHandler(string itemName, int amount);
```



Подключение сигналов — одна из самых распространенных операций в Godot, и API предоставляет множество вариантов для этого, которые описаны ниже. Блок кода ниже показывает рекомендуемый подход.



```gdscript
func _ready():
	var button = Button.new()
	# `button_down` здесь — тип Signal Variant. Поэтому мы вызываем метод Signal.connect(), а не Object.connect().
	# Более подробный обзор API см. в обсуждении ниже.
	button.button_down.connect(_on_button_down)

	# Это предполагает, что существует класс `Player`, который определяет сигнал `hit`.
	var player = Player.new()
	# Мы снова используем Signal.connect(), а также метод Callable.bind(),
	# который возвращает новый Callable с привязанными параметрами.
	player.hit.connect(_on_player_hit.bind("sword", 100))

func _on_button_down():
	print("Кнопка нажата!")

func _on_player_hit(weapon_type, damage):
	print("Hit with weapon %s for %d damage." % [weapon_type, damage])
```




```csharp
public override void _Ready()
{
	var button = new Button();
	// C# поддерживает передачу сигналов как событий, поэтому мы можем использовать следующую идиоматическую конструкцию:
	button.ButtonDown += OnButtonDown;

	// Это предполагает, что существует класс `Player`, который определяет сигнал `Hit`.
	var player = new Player();
	// Мы можем использовать лямбда-выражения, когда нам нужно привязать дополнительные параметры.
	player.Hit += () => OnPlayerHit("sword", 100);
}

private void OnButtonDown()
{
	GD.Print("Кнопка нажата!");
}

private void OnPlayerHit(string weaponType, int damage)
{
	GD.Print($"Hit with weapon {weaponType} for {damage} damage.");
}
```



**`Object.connect()` или `Signal.connect()`?**
Как видно выше, рекомендуемый метод для подключения сигналов — не `Object.connect`. В блоке кода ниже показаны четыре варианта подключения сигналов с использованием либо этого устаревшего метода, либо рекомендуемого `Signal.connect`, а также с использованием либо неявного [Callable](type-Callable.md), либо определенного вручную.



```gdscript
func _ready():
	var button = Button.new()
	# Вариант 1: Object.connect() с неявным вызовом для определенной функции.
	button.connect("button_down", _on_button_down)
	# Вариант 2: Object.connect() с созданным Callable, использующим целевое имя объекта и метода.
	button.connect("button_down", Callable(self, "_on_button_down"))
	# Вариант 3: Signal.connect() с неявным вызовом для определенной функции.
	button.button_down.connect(_on_button_down)
	# Вариант 4: Signal.connect() с созданным Callable, использующим целевое имя объекта и метода.
	button.button_down.connect(Callable(self, "_on_button_down"))

func _on_button_down():
	print("Кнопка нажата!")
```




```csharp
public override void _Ready()
{
	var button = new Button();
	// Вариант 1: В C# мы можем использовать сигналы как события и подключаться с помощью следующего идиоматического синтаксиса:
	button.ButtonDown += OnButtonDown;
	// Вариант 2: GodotObject.Connect() с созданным Callable из группы методов.
	button.Connect(Button.SignalName.ButtonDown, Callable.From(OnButtonDown));
	// Вариант 3: GodotObject.Connect() с созданным Callable, использующим целевое имя объекта и метода.
	button.Connect(Button.SignalName.ButtonDown, new Callable(this, MethodName.OnButtonDown));
}

private void OnButtonDown()
{
	GD.Print("Кнопка нажата!");
}
```



Хотя все варианты имеют одинаковый результат (`BaseButton.button_down` `button` будет подключен к `_on_button_down`), **вариант 3** предлагает лучшую проверку: он выведет ошибку времени компиляции, если `button_down` [Signal](type-Signal.md) или `_on_button_down` [Callable](type-Callable.md) не определены. С другой стороны, **вариант 2** полагается только на имена строк и сможет проверить только одно из имен во время выполнения: он выдаст ошибку во время выполнения, если `"button_down"` не является сигналом или если `"_on_button_down"` не является методом в объекте `self`. Основная причина использования опций 1, 2 или 4 — если вам действительно нужно использовать строки (например, для программного подключения сигналов на основе строк, считанных из файла конфигурации). В противном случае, опция 3 является рекомендуемым (и самым быстрым) методом.
**Связывание и передача параметров:**
Синтаксис для связывания параметров осуществляется через `Callable.bind`, который возвращает копию [Callable](type-Callable.md) с привязанными параметрами.
При вызове `emit` или `Object.emit_signal` также могут быть переданы параметры сигнала. В примерах ниже показана связь между этими параметрами сигнала и привязанными параметрами.



```gdscript
func _ready():
	# Это предполагает, что существует класс `Player`, который определяет сигнал `hit`.
	var player = Player.new()
	# Использование Callable.bind().
	player.hit.connect(_on_player_hit.bind("sword", 100))

	# Параметры, добавленные при передаче сигнала, передаются в первую очередь.
	player.hit.emit("Dark lord", 5)

# При отправке мы передаем два аргумента (`hit_by`, `level`),
# и при подключении привязать еще два аргумента (`weapon_type`, `damage`).
func _on_player_hit(hit_by, level, weapon_type, damage):
	print("Hit by %s (level %d) with weapon %s for %d damage." % [hit_by, level, weapon_type, damage])
```




```csharp
public override void _Ready()
{
	// Это предполагает, что существует класс `Player`, который определяет сигнал `Hit`.
	var player = new Player();
	// Использование лямбда-выражений, создающих замыкание, которое захватывает дополнительные параметры.
	// Лямбда получает только параметры, определенные делегатом сигнала.
	player.Hit += (hitBy, level) => OnPlayerHit(hitBy, level, "sword", 100);

	// Параметры, добавленные при передаче сигнала, передаются в первую очередь.
	player.EmitSignal(SignalName.Hit, "Dark lord", 5);
}

// При отправке мы передаем два аргумента (`hit_by`, `level`),
// и при подключении привязать еще два аргумента (`weapon_type`, `damage`).
private void OnPlayerHit(string hitBy, int level, string weaponType, int damage)
{
	GD.Print($"Hit by {hitBy} (level {level}) with weapon {weaponType} for {damage} damage.");
}
```



**Примечание:** В логическом контексте сигнал будет оцениваться как `false`, если он равен null (см. `is_null`). В противном случае сигнал всегда будет оцениваться как `true`.

## Руководства

- [Using Signals](../manual/getting_started/step_by_step/signals.html)
- [GDScript Basics](../manual/tutorials/scripting/gdscript/gdscript_basics.html#signals)

## Методы

<a id="entry-0b87adb3394786"></a>

### `connect(callable: Callable, flags: int = 0) → int`

[callable.cpp, строка 543](../source/core/6f02bd891aa01c.html#f54)

Соединяет этот сигнал с указанным `callable`. Дополнительно можно указать `flags` для настройки поведения соединения (см. константы `Object.ConnectFlags`). Вы можете передать дополнительные аргументы в связанный `callable`, используя `Callable.bind`. 
Сигнал может быть соединён с одним и тем же [Callable](type-Callable.md) только один раз. Если сигнал уже соединён, метод вернёт `ERR_INVALID_PARAMETER` и сгенерирует ошибку, за исключением случая, когда сигнал соединён с флагом `Object.CONNECT_REFERENCE_COUNTED`. Чтобы избежать этого, сначала используйте `is_connected` для проверки существующих соединений. 


```
for button in $Buttons.get_children(): 
	button.pressed.connect(_on_pressed.bind(button)) 

func _on_pressed(button): 
	print(button.name, " was pressed") 
```

 
**Примечание:** Если объект `callable` освобождён, соединение будет потеряно.

<a id="entry-c902e20d27ec9a"></a>

### `disconnect(callable: Callable) → void`

[callable.cpp, строка 550](../source/core/6f02bd891aa01c.html#f55)

Отключает этот сигнал от указанного [Callable](type-Callable.md). Если соединение не существует, генерирует ошибку. Используйте `is_connected`, чтобы убедиться, что соединение существует.

<a id="entry-caa3bd7a00794f"></a>

### `emit() → void`

[callable.cpp, строка 534](../source/core/6f02bd891aa01c.html#f53)

Модификаторы `vararg const`

Выдает этот сигнал. Все [Callable](type-Callable.md), подключенные к этому сигналу, будут активированы. Этот метод поддерживает переменное количество аргументов, поэтому параметры можно передавать в виде списка, разделенного запятыми.

<a id="entry-cfad1b956ea0be"></a>

### `get_connections() → Array`

[callable.cpp, строка 570](../source/core/6f02bd891aa01c.html#f58)

Модификаторы `const`

Возвращает [Array](type-Array.md) соединений для этого сигнала. Каждое соединение представлено как [Dictionary](type-Dictionary.md), который содержит три записи:
- `signal` — ссылка на этот сигнал;
- `callable` — ссылка на подключенный [Callable](type-Callable.md);
- `flags` — комбинация `Object.ConnectFlags`.

<a id="entry-1a031186944685"></a>

### `get_name() → StringName`

[callable.cpp, строка 500](../source/core/6f02bd891aa01c.html#f45)

Модификаторы `const`

Возвращает имя этого сигнала.

<a id="entry-a90e7a85e4c366"></a>

### `get_object() → Object`

[callable.cpp, строка 492](../source/core/6f02bd891aa01c.html#f43)

Модификаторы `const`

Возвращает объект, испускающий этот сигнал.

<a id="entry-a5d1f264e4fd99"></a>

### `get_object_id() → int`

[callable.cpp, строка 496](../source/core/6f02bd891aa01c.html#f44)

Модификаторы `const`

Возвращает идентификатор объекта, испускающего этот сигнал (см. `Object.get_instance_id`).

<a id="entry-c5eaf94d65329e"></a>

### `has_connections() → bool`

[callable.cpp, строка 563](../source/core/6f02bd891aa01c.html#f57)

Модификаторы `const`

Возвращает `true`, если к этому сигналу подключен какой-либо [Callable](type-Callable.md).

<a id="entry-5c60c1bf428ab6"></a>

### `is_connected(callable: Callable) → bool`

[callable.cpp, строка 556](../source/core/6f02bd891aa01c.html#f56)

Модификаторы `const`

Возвращает `true`, если указанный [Callable](type-Callable.md) подключен к этому сигналу.

<a id="entry-76d9fc1f268ec0"></a>

### `is_null() → bool`

[callable.h, строка 183](../source/core/f06e1fee2cd20a.html#f6)

Модификаторы `const`

Возвращает `true`, если этот [Signal](type-Signal.md) не имеет объекта и имя сигнала пустое. Эквивалентно `signal == Signal()`.

## Конструкторы

<a id="entry-cc27599176a019"></a>

### `Signal() → Signal`

[callable.cpp, строка 586](../source/core/6f02bd891aa01c.html#f59) · [callable.cpp, строка 593](../source/core/6f02bd891aa01c.html#f60) · [callable.h, строка 205](../source/core/f06e1fee2cd20a.html#f7) · [Signal.cs, строка 27](../source/modules/bee9a7e5a12e52.html#f0)

Создает пустой [Signal](type-Signal.md) без привязанного имени объекта или сигнала.

<a id="entry-3325390cb466b6"></a>

### `Signal(from: Signal) → Signal`

[callable.cpp, строка 586](../source/core/6f02bd891aa01c.html#f59) · [callable.cpp, строка 593](../source/core/6f02bd891aa01c.html#f60) · [callable.h, строка 205](../source/core/f06e1fee2cd20a.html#f7) · [Signal.cs, строка 27](../source/modules/bee9a7e5a12e52.html#f0)

Создает [Signal](type-Signal.md) как копию заданного [Signal](type-Signal.md).

<a id="entry-5312c141a98943"></a>

### `Signal(object: Object, signal: StringName) → Signal`

[callable.cpp, строка 586](../source/core/6f02bd891aa01c.html#f59) · [callable.cpp, строка 593](../source/core/6f02bd891aa01c.html#f60) · [callable.h, строка 205](../source/core/f06e1fee2cd20a.html#f7) · [Signal.cs, строка 27](../source/modules/bee9a7e5a12e52.html#f0)

Создает объект [Signal](type-Signal.md), ссылающийся на сигнал с именем `signal` в указанном `object`.

## Операторы

<a id="entry-91847335dc8c7a"></a>

### `operator !=(right: Signal) → bool`

Возвращает `true`, если сигналы не имеют одного и того же объекта и имени.

<a id="entry-091f0a716051ff"></a>

### `operator ==(right: Signal) → bool`

Возвращает `true`, если оба сигнала имеют один и тот же объект и имя.

## Реализация в исходниках

- [core/variant/callable.cpp](../source/core/6f02bd891aa01c.html)
- [core/variant/callable.h](../source/core/f06e1fee2cd20a.html)

## Операции бинарного интерфейса Variant

Отдельный деструктор · да. Доступ по ключу · нет.

- `Signal == Variant → bool`
- `Signal != Variant → bool`
- `Signal not  → bool`
- `Signal == Signal → bool`
- `Signal != Signal → bool`
- `Signal in Dictionary → bool`
- `Signal in Array → bool`
- Конструктор ABI №0 · `Signal()`
- Конструктор ABI №1 · `Signal(from: Signal)`
- Конструктор ABI №2 · `Signal(object: Object, signal: StringName)`
