# MainLoop

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MainLoop.xml)

Абстрактный базовый класс для основного цикла игры.

[MainLoop](type-MainLoop.md) — абстрактный базовый класс для игрового цикла проекта Godot. Он наследуется [SceneTree](type-SceneTree.md), который является реализацией игрового цикла по умолчанию, используемой в проектах Godot, хотя также возможно написать и использовать свой собственный подкласс [MainLoop](type-MainLoop.md) вместо дерева сцены.
При запуске приложения необходимо предоставить ОС реализацию [MainLoop](type-MainLoop.md); в противном случае приложение завершит работу. Это происходит автоматически (и создается [SceneTree](type-SceneTree.md)), если только [MainLoop](type-MainLoop.md) [Script](type-Script.md) не предоставлен из командной строки (например, `godot -s my_loop.gd`) или не перезаписана настройка проекта `ProjectSettings.application/run/main_loop_type`.
Вот пример скрипта, реализующего простой [MainLoop](type-MainLoop.md):



```gdscript
class_name CustomMainLoop
extends MainLoop

var time_elapsed = 0

func _initialize():
	print("Initialized:")
	print("  Starting time: %s" % str(time_elapsed))

func _process(delta):
	time_elapsed += delta
	# Верните true, чтобы завершить основной цикл..
	return Input.get_mouse_button_mask() != 0 || Input.is_key_pressed(KEY_ESCAPE)

func _finalize():
	print("Finalized:")
	print("  End time: %s" % str(time_elapsed))
```




```csharp
using Godot;

[GlobalClass]
public partial class CustomMainLoop : MainLoop
{
	private double _timeElapsed = 0;

	public override void _Initialize()
	{
		GD.Print("Initialized:");
		GD.Print($"  Starting Time: {_timeElapsed}");
	}

	public override bool _Process(double delta)
	{
		_timeElapsed += delta;
		// Верните true, чтобы завершить основной цикл..
		return Input.GetMouseButtonMask() != 0 || Input.IsKeyPressed(Key.Escape);
	}

	private void _Finalize()
	{
		GD.Print("Finalized:");
		GD.Print($"  End Time: {_timeElapsed}");
	}
}
```

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-d7780ecd39c3e5"></a>

### `_finalize() → void`

Модификаторы `virtual`

Вызывается перед завершением работы программы.

<a id="entry-75b80fb2beb13d"></a>

### `_initialize() → void`

Модификаторы `virtual`

Вызывается один раз во время инициализации.

<a id="entry-6ea639449df21f"></a>

### `_physics_process(delta: float) → bool`

Модификаторы `virtual`

Вызывается каждый физический тик. `delta` — это логическое время между физическими тиками в секундах, равное `Engine.time_scale` / `Engine.physics_ticks_per_second`. Эквивалентно `Node._physics_process`.
Если метод реализован, он должен возвращать логическое значение. `true` завершает основной цикл, а `false` позволяет перейти к следующему шагу.
**Примечание:** `_physics_process` может быть вызван до `Engine.max_physics_steps_per_frame` раз за (неактивный) кадр. Это ограничение по шагам может быть достигнуто, когда движок испытывает проблемы с производительностью.
**Примечание:** Накопленное значение `delta` может отличаться от реального количества секунд.

<a id="entry-f142ef0c123778"></a>

### `_process(delta: float) → bool`

Модификаторы `virtual`

Вызывается в каждом бездействующем кадре, перед рендерингом и после обработки физических тактов. `delta` — это время между кадрами в секундах. Эквивалентно `Node._process`.
Если метод реализован, он должен возвращать логическое значение. `true` завершает основной цикл, а `false` позволяет перейти к следующему кадру.
**Примечание:** Когда движок испытывает трудности и частота кадров снижается, `delta` увеличивается. При увеличении `delta` он ограничен максимальным значением `Engine.time_scale` * `Engine.max_physics_steps_per_frame` / `Engine.physics_ticks_per_second`. В результате накопленное значение `delta` может не отражать реальное время.
**Примечание:** Если `--fixed-fps` включен или движок работает в режиме Movie Maker (см. [MovieWriter](type-MovieWriter.md)), параметр `delta` всегда будет одинаковым для каждого кадра, независимо от времени рендеринга.
**Примечание:** Дельта-кадр может быть обработана `OS.delta_smoothing`, если эта функция включена в проекте.

## Сигналы

<a id="entry-eac1952908cebd"></a>

### `on_request_permissions_result(permission: String, granted: bool)`

Выдается, когда пользователь отвечает на запрос разрешения.

## Константы и перечисления

<a id="entry-ab6e7f98e5ca91"></a>

### `NOTIFICATION_OS_MEMORY_WARNING`

Значение `2009`

Уведомление, полученное от ОС, когда приложение превышает выделенную ему память.
Специально для платформы iOS.

<a id="entry-0e10690d44c4f4"></a>

### `NOTIFICATION_TRANSLATION_CHANGED`

Значение `2010`

Уведомление получено, когда переводы могли измениться. Может быть вызвано изменением пользователем локали. Может использоваться для реагирования на изменения языка, например, для изменения строк пользовательского интерфейса на лету. Полезно при работе со встроенной поддержкой перевода, например `Object.tr`.

<a id="entry-ae4575d9584250"></a>

### `NOTIFICATION_WM_ABOUT`

Значение `2011`

Уведомление, полученное от ОС при отправке запроса на информацию «О программе».
Специально для платформы macOS.

<a id="entry-aa695394e7ce09"></a>

### `NOTIFICATION_CRASH`

Значение `2012`

Уведомление получено от обработчика сбоев Godot, когда движок собирается рухнуть.
Реализовано на настольных платформах, если обработчик сбоев включен.

<a id="entry-6ef4d7a3557409"></a>

### `NOTIFICATION_OS_IME_UPDATE`

Значение `2013`

Уведомление от операционной системы при обновлении механизма ввода (например, при изменении положения курсора IME или строки ввода).
Реализовано на настольных и веб-платформах.

<a id="entry-422a432f340679"></a>

### `NOTIFICATION_APPLICATION_RESUMED`

Значение `2014`

Уведомление, полученное от ОС при возобновлении работы приложения.
Специально для платформ Android и iOS.

<a id="entry-254dd731921b67"></a>

### `NOTIFICATION_APPLICATION_PAUSED`

Значение `2015`

Уведомление, полученное от ОС, когда приложение приостановлено.
Специально для платформ Android и iOS.
**Примечание:** В iOS у вас есть всего около 5 секунд, чтобы завершить задачу, запущенную этим сигналом. Если вы превысите это время, iOS завершит приложение вместо того, чтобы приостановить его.

<a id="entry-9aa12e07aaa5c3"></a>

### `NOTIFICATION_APPLICATION_FOCUS_IN`

Значение `2016`

Уведомление, полученное от ОС, когда приложение находится в фокусе, т. е. при изменении фокуса с рабочего стола ОС или стороннего приложения на любое открытое окно экземпляра Godot.
Реализовано на настольных и мобильных платформах.

<a id="entry-4ca50afa7fd6f0"></a>

### `NOTIFICATION_APPLICATION_FOCUS_OUT`

Значение `2017`

Уведомление, полученное от ОС, когда приложение расфокусировано, т. е. при изменении фокуса с любого открытого окна экземпляра Godot на рабочий стол ОС или стороннее приложение.
Реализовано на настольных и мобильных платформах.

<a id="entry-af02e0239a23ac"></a>

### `NOTIFICATION_TEXT_SERVER_CHANGED`

Значение `2018`

Получено уведомление при смене текстового сервера.

<a id="entry-034d6976921575"></a>

### `NOTIFICATION_APPLICATION_PIP_MODE_ENTERED`

Значение `2019`

Уведомление приходит, когда приложение переходит в режим "картинка в картинке".

<a id="entry-fa868797ba5cec"></a>

### `NOTIFICATION_APPLICATION_PIP_MODE_EXITED`

Значение `2020`

Уведомление приходит при выходе приложения из режима "картинка в картинке".

## Реализация в исходниках

- [core/os/main_loop.cpp](../source/core/ba68ff9bed91b2.html)
- [core/os/main_loop.h](../source/core/9dc21e6833b919.html)
