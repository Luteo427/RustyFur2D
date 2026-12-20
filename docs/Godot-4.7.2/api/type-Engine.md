# Engine

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Engine.xml)

Предоставляет доступ к свойствам движка.

Синглтон [Engine](type-Engine.md) позволяет вам запрашивать и изменять параметры времени выполнения проекта, такие как количество кадров в секунду, масштаб времени и другие. Он также хранит информацию о текущей сборке Godot, например, текущую версию.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-7c23b4178eac77"></a>

### `capture_script_backtraces(include_variables: bool = false) → ScriptBacktrace[]`

[core_bind.cpp, строка 2045](../source/core/4d5744a7510ae3.html#f247)

Модификаторы `const`

Захватывает и возвращает обратные трассировки из всех зарегистрированных языков скриптов.
По умолчанию возвращаемый [ScriptBacktrace](type-ScriptBacktrace.md) будет содержать только кадры стека в сборках редактора и отладочных сборках. Чтобы включить их также для сборок выпуска, вам необходимо включить `ProjectSettings.debug/settings/gdscript/always_track_call_stacks`.
Если `include_variables` имеет значение `true`, обратная трассировка также будет включать имена и значения любых глобальных переменных (например, автозагрузочных синглтонов) в точке захвата, а также локальных переменных и переменных-членов класса в каждом кадре стека. Однако это будет учитываться только при запуске игры с подключенным отладчиком, например, при запуске игры из редактора. Чтобы включить его также для экспортных сборок, вам необходимо включить `ProjectSettings.debug/settings/gdscript/always_track_local_variables`.
**Предупреждение:** Когда `include_variables` равен `true`, любые захваченные переменные могут потенциально (например, с обратными трассировками GDScript) быть их фактическими значениями, включая любые ссылки на объекты. Это означает, что сохранение такого [ScriptBacktrace](type-ScriptBacktrace.md) предотвратит освобождение этих объектов, поэтому обычно рекомендуется этого не делать.

<a id="entry-e9cc48395608de"></a>

### `get_architecture_name() → String`

[engine.cpp, строка 251](../source/core/1170774c2121e2.html#f30) · [core_bind.cpp, строка 1983](../source/core/4d5744a7510ae3.html#f236)

Модификаторы `const`

Возвращает имя архитектуры ЦП, для которой был собран двоичный файл Godot. Возможные возвращаемые значения включают `"x86_64"`, `"x86_32"`, `"arm64"`, `"arm32"`, `"rv64"`, `"ppc64"`, `"loongarch64"`, `"wasm64"` и `"wasm32"`.
Чтобы определить, является ли текущая сборка 64-разрядной, или тип архитектуры, не используйте имя архитектуры. Вместо этого используйте `OS.has_feature` для проверки тега функции `"64"` или тегов, таких как `"x86"` или `"arm"`. Более подробную информацию см. в документации [Теги функций](../manual/tutorials/export/feature_tags.html).
**Примечание:** Этот метод *не* возвращает имя архитектуры ЦП системы (как `OS.get_processor_name`). Например, при запуске двоичного файла Godot `x86_32` в системе `x86_64` возвращаемое значение по-прежнему будет `"x86_32"`.

<a id="entry-9f91dac5b25005"></a>

### `get_author_info() → Dictionary`

[engine.cpp, строка 193](../source/core/1170774c2121e2.html#f25) · [core_bind.cpp, строка 1963](../source/core/4d5744a7510ae3.html#f231)

Модификаторы `const`

Возвращает информацию об авторе движка в виде [Dictionary](type-Dictionary.md), где каждая запись представляет собой [Array](type-Array.md) строк с именами известных участников движка Godot: `lead_developers`, `founders`, `project_managers` и `developers`.

<a id="entry-02d07bc19ae163"></a>

### `get_copyright_info() → Dictionary[]`

[engine.cpp, строка 204](../source/core/1170774c2121e2.html#f26) · [core_bind.cpp, строка 1967](../source/core/4d5744a7510ae3.html#f232)

Модификаторы `const`

Возвращает [Array](type-Array.md) словарей с информацией об авторских правах для каждого компонента исходного кода Godot.
Каждый [Dictionary](type-Dictionary.md) содержит идентификатор `name` и массив `parts` словарей. Он подробно описывает компонент с помощью следующих записей:
- `files` - [Array](type-Array.md) путей к файлам из исходного кода, затронутого этим компонентом;
- `copyright` - [Array](type-Array.md) владельцев этого компонента;
- `license` - Лицензия, применяемая к этому компоненту (например, "[Expat](https://en.wikipedia.org/wiki/MIT_License#Ambiguity_and_variants)" или "[CC-BY-4.0](https://creativecommons.org/licenses/by/4.0/)").

<a id="entry-9aff561b9881ff"></a>

### `get_donor_info() → Dictionary`

[engine.cpp, строка 226](../source/core/1170774c2121e2.html#f27) · [core_bind.cpp, строка 1971](../source/core/4d5744a7510ae3.html#f233)

Модификаторы `const`

Возвращает [Словарь] категоризированных имен доноров. Каждая запись — это [Array](type-Array.md) строк:
{`platinum_sponsors`, `gold_sponsors`, `silver_sponsors`, `bronze_sponsors`, `mini_sponsors`, `gold_donors`, `silver_donors`, `bronze_donors`}

<a id="entry-ddedc1de0ccee6"></a>

### `get_frames_drawn() → int`

[engine.cpp, строка 119](../source/core/1170774c2121e2.html#f14) · [core_bind.cpp, строка 1950](../source/core/4d5744a7510ae3.html#f228)

Возвращает общее количество кадров, отрисованных с момента запуска движка.
**Примечание:** На платформах headless или если рендеринг отключен с помощью `--disable-render-loop` через командную строку, этот метод всегда возвращает `0`. См. также `get_process_frames`.

<a id="entry-10c1f84a598636"></a>

### `get_frames_per_second() → float`

[core_bind.cpp, строка 1930](../source/core/4d5744a7510ae3.html#f223) · [engine.h, строка 134](../source/core/8abdfb8e8dd13e.html#f0)

Модификаторы `const`

Возвращает среднее количество кадров, отображаемых каждую секунду (FPS), также известное как частота кадров.

<a id="entry-2cf5deaea8965d"></a>

### `get_license_info() → Dictionary`

[engine.cpp, строка 239](../source/core/1170774c2121e2.html#f28) · [core_bind.cpp, строка 1975](../source/core/4d5744a7510ae3.html#f234)

Модификаторы `const`

Возвращает [Dictionary](type-Dictionary.md) лицензий, используемых Godot, и включенных сторонних компонентов. Каждая запись представляет собой имя лицензии (например, "[Expat](https://en.wikipedia.org/wiki/MIT_License#Ambiguity_and_variants)") и связанный с ней текст.

<a id="entry-19fd09009d1d79"></a>

### `get_license_text() → String`

[engine.cpp, строка 247](../source/core/1170774c2121e2.html#f29) · [core_bind.cpp, строка 1979](../source/core/4d5744a7510ae3.html#f235)

Модификаторы `const`

Возвращает полный текст лицензии Godot.

<a id="entry-b93060ba5d4be5"></a>

### `get_main_loop() → MainLoop`

[core_bind.cpp, строка 1954](../source/core/4d5744a7510ae3.html#f229)

Модификаторы `const`

Возвращает экземпляр [MainLoop](type-MainLoop.md). Обычно это основной [SceneTree](type-SceneTree.md) и он такой же, как `Node.get_tree`.
**Примечание:** Тип, созданный как основной цикл, может быть изменен с помощью `ProjectSettings.application/run/main_loop_type`.

<a id="entry-9c2117a70acaa5"></a>

### `get_physics_frames() → int`

[core_bind.cpp, строка 1934](../source/core/4d5744a7510ae3.html#f224) · [engine.h, строка 138](../source/core/8abdfb8e8dd13e.html#f1)

Модификаторы `const`

Возвращает общее количество кадров, пройденных с момента запуска движка. Это число увеличивается каждый **физический кадр**. См. также `get_process_frames`.
Этот метод можно использовать для более редкого запуска дорогостоящей логики без использования [Timer](type-Timer.md):



```gdscript
func _physics_process(_delta):
	if Engine.get_physics_frames() % 2 == 0:
		pass # Здесь дорогостоящая логика выполняется только один раз каждые 2 физических кадра.
```




```csharp
public override void _PhysicsProcess(double delta)
{
	base._PhysicsProcess(delta);

	if (Engine.GetPhysicsFrames() % 2 == 0)
	{
		// Здесь дорогостоящая логика выполняется только один раз каждые 2 физических кадра.
	}
}
```

<a id="entry-2debe88d5acd3d"></a>

### `get_physics_interpolation_fraction() → float`

[core_bind.cpp, строка 1918](../source/core/4d5744a7510ae3.html#f220) · [engine.h, строка 143](../source/core/8abdfb8e8dd13e.html#f6)

Модификаторы `const`

Возвращает дробь через текущий физический тик, в котором мы находимся во время рендеринга кадра. Это можно использовать для реализации интерполяции с фиксированным временным шагом.

<a id="entry-4647a80646524b"></a>

### `get_process_frames() → int`

[core_bind.cpp, строка 1938](../source/core/4d5744a7510ae3.html#f225) · [engine.h, строка 139](../source/core/8abdfb8e8dd13e.html#f2)

Модификаторы `const`

Возвращает общее количество кадров, пройденных с момента запуска движка. Это число увеличивается каждый **кадр процесса**, независимо от того, включен ли цикл рендеринга. См. также `get_frames_drawn` и `get_physics_frames`.
Этот метод можно использовать для менее частого запуска дорогостоящей логики без использования [Timer](type-Timer.md):



```gdscript
func _process(_delta):
	if Engine.get_process_frames() % 5 == 0:
		pass # Здесь дорогостоящая логика выполняется только один раз за каждые 5 кадров обработки (рендеринга).
```




```csharp
public override void _Process(double delta)
{
	base._Process(delta);

	if (Engine.GetProcessFrames() % 5 == 0)
	{
		// Здесь дорогостоящая логика выполняется только один раз за каждые 5 кадров обработки (рендеринга).
	}
}
```

<a id="entry-66e812f4d7f4eb"></a>

### `get_script_language(index: int) → ScriptLanguage`

[core_bind.cpp, строка 2041](../source/core/4d5744a7510ae3.html#f246)

Модификаторы `const`

Возвращает экземпляр [ScriptLanguage](type-ScriptLanguage.md) с заданным `index`.

<a id="entry-7bdeed6aaaaf6d"></a>

### `get_script_language_count() → int`

[core_bind.cpp, строка 2037](../source/core/4d5744a7510ae3.html#f245)

Возвращает количество доступных языков для скриптов. Используйте с `get_script_language`.

<a id="entry-f1fefeb3f14736"></a>

### `get_singleton(name: StringName) → Object`

[engine.cpp, строка 418](../source/core/1170774c2121e2.html#f54) · [core_bind.h, строка 576](../source/core/d0baafe13b0a4f.html#f10)

Модификаторы `const`

Возвращает глобальный синглтон с заданным `name` или `null`, если он не существует. Часто используется для плагинов. См. также `has_singleton` и `get_singleton_list`.
**Примечание:** Глобальные синглтоны — это не то же самое, что автоматически загружаемые узлы, которые настраиваются в настройках проекта.

<a id="entry-b745d3f6b11024"></a>

### `get_singleton_list() → PackedStringArray`

[core_bind.cpp, строка 2017](../source/core/4d5744a7510ae3.html#f242)

Модификаторы `const`

Возвращает список имен всех доступных глобальных синглтонов. См. также `get_singleton`.

<a id="entry-8ba11deff1eddc"></a>

### `get_version_info() → Dictionary`

[engine.cpp, строка 153](../source/core/1170774c2121e2.html#f22) · [core_bind.cpp, строка 1959](../source/core/4d5744a7510ae3.html#f230)

Модификаторы `const`

Возвращает информацию о текущей версии движка в виде [Dictionary](type-Dictionary.md), содержащего следующие записи:
- `major` - номер основной версии в виде целого числа;
- `minor` - номер дополнительной версии в виде целого числа;
- `patch` - номер версии исправления в виде целого числа;
- `hex` - полная версия, закодированная в виде шестнадцатеричного целого числа с одним байтом (2 шестнадцатеричные цифры) на число (см. пример ниже);
- `status` - статус (например, "beta", "rc1", "rc2", "stable" и т. д.) в виде строки;
- `build` - имя сборки (например, "custom_build") в виде строки;
- `hash` - полный хэш коммита Git в виде строки;
- `timestamp` - Содержит дату коммита Git UNIX timestamp в секундах как int или `0`, если недоступно;
- `string` - `major`, `minor`, `patch`, `status` и `build` в одной строке.
Значение `hex` кодируется следующим образом, слева направо: один байт для основной версии, один байт для второстепенной, один байт для версии патча. Например, "3.1.12" будет `0x03010C`.
**Примечание:** Значение `hex` по-прежнему является [int](type-int.md) внутренне, и его вывод даст вам его десятичное представление, которое не имеет особого смысла. Используйте шестнадцатеричные литералы для быстрого сравнения версий из кода:



```gdscript
if Engine.get_version_info().hex >= 0x040100:
	pass # Выполните действия, характерные для версии 4.1 или более поздней.
else:
	pass # Выполните действия, характерные для версий до 4.1.
```




```csharp
if ((int)Engine.GetVersionInfo()["hex"] >= 0x040100)
{
	// Выполните действия, характерные для версии 4.1 или более поздней.
}
else
{
	// Выполните действия, характерные для версий до 4.1.
}
```

<a id="entry-3065d2287279ee"></a>

### `get_write_movie_path() → String`

[engine.cpp, строка 403](../source/core/1170774c2121e2.html#f50) · [core_bind.cpp, строка 2067](../source/core/4d5744a7510ae3.html#f251)

Модификаторы `const`

Возвращает путь к выходному файлу [MovieWriter](type-MovieWriter.md) или пустую строку, если движок не был запущен в режиме Movie Maker. Путь по умолчанию можно изменить в `ProjectSettings.editor/movie_writer/movie_file`.

<a id="entry-7c16b27adcc672"></a>

### `has_singleton(name: StringName) → bool`

[engine.cpp, строка 387](../source/core/1170774c2121e2.html#f48) · [core_bind.cpp, строка 1991](../source/core/4d5744a7510ae3.html#f238)

Модификаторы `const`

Возвращает `true`, если синглтон с указанным `name` существует в глобальной области видимости. См. также `get_singleton`.



```gdscript
print(Engine.has_singleton("OS"))          # Prints true
print(Engine.has_singleton("Engine"))      # Prints true
print(Engine.has_singleton("AudioServer")) # Prints true
print(Engine.has_singleton("Unknown"))     # Prints false
```




```csharp
GD.Print(Engine.HasSingleton("OS"));          // Prints True
GD.Print(Engine.HasSingleton("Engine"));      // Prints True
GD.Print(Engine.HasSingleton("AudioServer")); // Prints True
GD.Print(Engine.HasSingleton("Unknown"));     // Prints False
```



**Примечание:** Глобальные синглтоны — это не то же самое, что автоматически загружаемые узлы, которые настраиваются в настройках проекта.

<a id="entry-4a1fa33698fa27"></a>

### `is_editor_hint() → bool`

[core_bind.cpp, строка 2059](../source/core/4d5744a7510ae3.html#f249) · [engine.h, строка 172](../source/core/8abdfb8e8dd13e.html#f8) · [engine.h, строка 184](../source/core/8abdfb8e8dd13e.html#f16)

Модификаторы `const`

Возвращает `true`, если скрипт в данный момент выполняется внутри редактора, в противном случае возвращает `false`. Это полезно для скриптов `@tool` для условной отрисовки помощников редактора или предотвращения случайного запуска «игрового» кода, который может повлиять на состояние сцены в редакторе:



```gdscript
if Engine.is_editor_hint():
	draw_gizmos()
else:
	simulate_physics()
```




```csharp
if (Engine.IsEditorHint())
	DrawGizmos();
else
	SimulatePhysics();
```



См. [Запуск кода в редакторе](../manual/tutorials/plugins/running_code_in_the_editor.html) в документации для получения дополнительной информации.
**Примечание:** Чтобы определить, запущен ли скрипт в редакторе *build* (например, при нажатии `F5`), вместо этого используйте `OS.has_feature` с аргументом `"editor"`. `OS.has_feature("editor")` оценивается как `true` как при запуске скрипта в редакторе, так и при запуске проекта из редактора, но возвращает `false` при запуске из экспортированного проекта.

<a id="entry-41d231da6c13de"></a>

### `is_embedded_in_editor() → bool`

[engine.cpp, строка 435](../source/core/1170774c2121e2.html#f58) · [core_bind.cpp, строка 2063](../source/core/4d5744a7510ae3.html#f250)

Модификаторы `const`

Возвращает `true`, если движок запущен встроенным в редактор. Это полезно для предотвращения попыток обновления режима окна или флагов окна, которые не поддерживаются при запуске проекта, встроенного в редактор.

<a id="entry-8b935be2cbf6e8"></a>

### `is_in_physics_frame() → bool`

[core_bind.cpp, строка 1987](../source/core/4d5744a7510ae3.html#f237) · [engine.h, строка 140](../source/core/8abdfb8e8dd13e.html#f3)

Модификаторы `const`

Возвращает `true`, если движок находится внутри фиксированного шага физического процесса основного цикла.


```
func _enter_tree():
	# В зависимости от того, когда узел добавляется в дерево,
	# печатает либо "true" или "false".
	print(Engine.is_in_physics_frame())

func _process(delta):
	print(Engine.is_in_physics_frame()) # Prints false

func _physics_process(delta):
	print(Engine.is_in_physics_frame()) # Prints true
```

<a id="entry-df997b98e8e506"></a>

### `register_script_language(language: ScriptLanguage) → int`

[core_bind.cpp, строка 2027](../source/core/4d5744a7510ae3.html#f243)

Перечисление результата `Error`

Регистрирует экземпляр [ScriptLanguage](type-ScriptLanguage.md), который будет доступен с `ScriptServer`.
Возвращает:
- `OK` об успехе;
- `ERR_UNAVAILABLE` если `ScriptServer` достиг лимита и не может зарегистрировать ни одного нового языка;
- `ERR_ALREADY_EXISTS` если `ScriptServer` уже содержит язык с похожим расширением/названием/типом.

<a id="entry-4e8d6f5f93db83"></a>

### `register_singleton(name: StringName, instance: Object) → void`

[core_bind.cpp, строка 1999](../source/core/4d5744a7510ae3.html#f240)

Регистрирует заданный [Object](type-Object.md) `instance` как синглтон, доступный глобально под `name`. Полезно для плагинов.

<a id="entry-850d3493b2a8fb"></a>

### `unregister_script_language(language: ScriptLanguage) → int`

[core_bind.cpp, строка 2032](../source/core/4d5744a7510ae3.html#f244)

Перечисление результата `Error`

Отменяет регистрацию экземпляра [ScriptLanguage](type-ScriptLanguage.md) из `ScriptServer`.
Возвращает:
- `OK` при успешном выполнении;
- `ERR_DOES_NOT_EXIST`, если язык не зарегистрирован в `ScriptServer`.

<a id="entry-d66f6999b05eab"></a>

### `unregister_singleton(name: StringName) → void`

[core_bind.cpp, строка 2011](../source/core/4d5744a7510ae3.html#f241)

Удаляет синглтон, зарегистрированный под `name`. Объект синглтон *не* освобожден. Работает только с определенными пользователем синглтонами, зарегистрированными с помощью `register_singleton`.

## Свойства

<a id="entry-46433137f9e455"></a>

### `max_fps`

Тип `int` · Запись `set_max_fps` · Чтение `get_max_fps` · По умолчанию `0`

Максимальное количество кадров, которые могут быть отрисованы в секунду (FPS). Значение `0` означает, что частота кадров не ограничена.
Ограничение FPS может быть полезно для снижения энергопотребления хост-машины, что уменьшает нагрев, уровень шума и продлевает срок службы батареи.
Если `ProjectSettings.display/window/vsync/vsync_mode` имеет значение **Enabled** или **Adaptive**, то этот параметр имеет приоритет, и максимальное количество FPS не может превышать частоту обновления монитора. См. также `DisplayServer.screen_get_refresh_rate`.
Если параметр `ProjectSettings.display/window/vsync/vsync_mode` включен, то на мониторах с включенной переменной частотой обновления (G-Sync/FreeSync) использование ограничения FPS на несколько кадров ниже частоты обновления монитора [уменьшит задержку ввода, избегая при этом разрывов изображения](https://blurbusters.com/howto-low-lag-vsync-on/). При более высоких частотах обновления разницу между ограничением FPS и частотой обновления монитора следует увеличить, чтобы обеспечить учет кадров при неточностях синхронизации. Оптимальная формула для значения ограничения FPS в этом сценарии: `r - (r * r) / 3600.0`, где `r` — частота обновления монитора.
**Примечание:** Фактическое количество кадров в секунду может быть ниже этого значения, если ЦП или ГП не справляются с логикой и рендерингом проекта.
**Примечание:** Фактическое количество кадров в секунду может быть ниже этого значения, если ЦП или ГП не успевают за логикой и рендерингом проекта.
**Примечание:** Если параметр `ProjectSettings.display/window/vsync/vsync_mode` отключен, ограничение частоты кадров до высокого значения, которое может стабильно достигаться системой, может уменьшить задержку ввода по сравнению с неограниченной частотой кадров. Поскольку это работает за счет обеспечения загрузки графического процессора ниже 100%, это снижение задержки эффективно только в сценариях, где узким местом является графический процессор, а не центральный процессор.

<a id="entry-1ccd8a18867d06"></a>

### `max_physics_steps_per_frame`

Тип `int` · Запись `set_max_physics_steps_per_frame` · Чтение `get_max_physics_steps_per_frame` · По умолчанию `8`

Максимальное количество шагов физики, которые могут быть смоделированы в каждом отрендеренном кадре.
**Примечание:** Значение по умолчанию настроено так, чтобы не допустить, чтобы дорогостоящие физические симуляции бесконечно запускали еще более дорогостоящие симуляции. Однако игра будет выглядеть замедленной, если FPS рендеринга меньше, чем `1 / max_physics_steps_per_frame` от `physics_ticks_per_second`. Это происходит, даже если `delta` постоянно используется в физических расчетах. Чтобы избежать этого, увеличьте `max_physics_steps_per_frame`, если вы увеличили `physics_ticks_per_second` значительно выше его значения по умолчанию.

<a id="entry-6ea18f19c39861"></a>

### `physics_jitter_fix`

Тип `float` · Запись `set_physics_jitter_fix` · Чтение `get_physics_jitter_fix` · По умолчанию `0.5`

Насколько физические тики синхронизированы с реальным временем. Если `0` или меньше, тики полностью синхронизированы. Более высокие значения заставляют игровые часы больше отклоняться от реальных часов, но они сглаживают колебания частоты кадров.
**Примечание:** Значение по умолчанию `0.5` должно быть достаточно хорошим для большинства случаев; значения выше `2` могут привести к тому, что игра будет реагировать на пропущенные кадры с заметной задержкой и не рекомендуются.
**Примечание:** При использовании пользовательского решения для интерполяции физики или в сетевой игре рекомендуется отключить исправление физического дрожания, установив это свойство в `0`.

<a id="entry-b06ef52b541d28"></a>

### `physics_ticks_per_second`

Тип `int` · Запись `set_physics_ticks_per_second` · Чтение `get_physics_ticks_per_second` · По умолчанию `60`

Количество фиксированных итераций в секунду. Этот параметр определяет, как часто запускаются моделирование физики и метод `Node._physics_process`.
Использование ЦП приблизительно зависит от частоты обновления физики. Однако при очень низкой частоте обновления (обычно ниже 30) поведение физики может нарушаться. При низкой частоте обновления ввод также может стать менее отзывчивым, поскольку может возникнуть разрыв между регистрацией ввода и ответом на следующий такт обновления физики. Высокая частота обновления обеспечивает более точное моделирование физики, особенно для быстро движущихся объектов. Например, в гоночных играх может быть полезно увеличить частоту обновления выше значения по умолчанию (60).
См. также `max_fps` и `ProjectSettings.physics/common/physics_ticks_per_second`.
**Примечание:** За один отрендеренный кадр может быть смоделировано максимум `max_physics_steps_per_frame` тактов физики. Если для обеспечения корректной работы рендеринга требуется больше физических тиков на каждый отрендеренный кадр, проект будет казаться замедленным (даже если `delta` постоянно используется в физических расчетах). Поэтому рекомендуется также увеличить `max_physics_steps_per_frame`, если `physics_ticks_per_second` значительно превышает значение по умолчанию.
**Примечание:** Рекомендуется включить [интерполяцию физики](../manual/tutorials/physics/interpolation/index.html), если вы изменяете `physics_ticks_per_second` на значение, не кратное `60`. Использование интерполяции физики позволит избежать дрожания изображения, когда частота обновления монитора и частота обновления физики не совпадают точно.

<a id="entry-f61dabe6846a84"></a>

### `print_error_messages`

Тип `bool` · Запись `set_print_error_messages` · Чтение `is_printing_error_messages` · По умолчанию `true`

Если `false`, прекращается вывод сообщений об ошибках и предупреждений на консоль и в журнал вывода редактора. Это можно использовать для скрытия сообщений об ошибках и предупреждений во время выполнения набора модульных тестов. Это свойство эквивалентно настройке проекта `ProjectSettings.application/run/disable_stderr`.
**Примечание:** Это свойство не влияет на вкладку «Ошибки» редактора при запуске проекта из редактора.
**Предупреждение:** Если установлено значение `false` в любом месте проекта, важные сообщения об ошибках могут быть скрыты, даже если они выдаются другими скриптами. В скрипте `@tool` это также повлияет на сам редактор. *Не* сообщайте об ошибках, не убедившись, что сообщения об ошибках включены (как по умолчанию).

<a id="entry-15a80826f0024c"></a>

### `print_to_stdout`

Тип `bool` · Запись `set_print_to_stdout` · Чтение `is_printing_to_stdout` · По умолчанию `true`

Если `false`, прекращает вывод сообщений (например, с помощью `@GlobalScope.print`) на консоль, в файлы журнала и в журнал вывода редактора. Это свойство эквивалентно настройке проекта `ProjectSettings.application/run/disable_stdout`.
**Примечание:** Это не прекращает вывод ошибок или предупреждений, создаваемых скриптами, на консоль или в файлы журнала, для получения более подробной информации см. `print_error_messages`.

<a id="entry-fb9660f7c64c1b"></a>

### `time_scale`

Тип `float` · Запись `set_time_scale` · Чтение `get_time_scale` · По умолчанию `1.0`

Множитель скорости, с которым обновляются игровые часы, по сравнению с реальным временем. Например, если установлено значение `2.0`, игра будет работать в два раза быстрее, а если установлено значение `0.5`, игра будет работать в два раза быстрее.
Это значение влияет на [Timer](type-Timer.md), [SceneTreeTimer](type-SceneTreeTimer.md) и все другие симуляции, которые используют `delta` время (например, `Node._process` и `Node._physics_process`).
**Примечание:** Рекомендуется сохранять это свойство выше `0.0`, так как в противном случае игра может вести себя непредсказуемо.
**Примечание:** Это не влияет на скорость воспроизведения звука. Используйте `AudioServer.playback_speed_scale` для регулировки скорости воспроизведения звука независимо от `Engine.time_scale`.
**Примечание:** Это не изменяет автоматически `physics_ticks_per_second`. При значениях выше `1.0` физическая симуляция может стать менее точной, так как каждый физический тик будет растягиваться на больший период времени двигателя. Если вы изменяете `Engine.time_scale` для ускорения симуляции в большой степени, рассмотрите также увеличение `physics_ticks_per_second`, чтобы сделать симуляцию более надежной.

## Дополнительные методы в дампе Windows

<a id="entry-f8ce862f8bd3cd"></a>

### `set_physics_ticks_per_second(physics_ticks_per_second: int) → void`

[engine.cpp, строка 48](../source/core/1170774c2121e2.html#f1) · [core_bind.cpp, строка 1894](../source/core/4d5744a7510ae3.html#f214)

Записывает значение свойства `physics_ticks_per_second`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cee14cca585f80"></a>

### `get_physics_ticks_per_second() → int`

[engine.cpp, строка 54](../source/core/1170774c2121e2.html#f2) · [core_bind.cpp, строка 1898](../source/core/4d5744a7510ae3.html#f215)

Возвращает значение свойства `physics_ticks_per_second`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-16262fc4bc1b49"></a>

### `set_max_physics_steps_per_frame(max_physics_steps: int) → void`

[engine.cpp, строка 62](../source/core/1170774c2121e2.html#f4) · [core_bind.cpp, строка 1902](../source/core/4d5744a7510ae3.html#f216)

Записывает значение свойства `max_physics_steps_per_frame`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-43c0ed5a8263f5"></a>

### `get_max_physics_steps_per_frame() → int`

[engine.cpp, строка 68](../source/core/1170774c2121e2.html#f5) · [core_bind.cpp, строка 1906](../source/core/4d5744a7510ae3.html#f217)

Возвращает значение свойства `max_physics_steps_per_frame`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-483da1f1fa88e2"></a>

### `set_physics_jitter_fix(physics_jitter_fix: float) → void`

[engine.cpp, строка 76](../source/core/1170774c2121e2.html#f7) · [core_bind.cpp, строка 1910](../source/core/4d5744a7510ae3.html#f218)

Записывает значение свойства `physics_jitter_fix`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b4c69f4a1cc5d6"></a>

### `get_physics_jitter_fix() → float`

[engine.cpp, строка 83](../source/core/1170774c2121e2.html#f8) · [core_bind.cpp, строка 1914](../source/core/4d5744a7510ae3.html#f219)

Возвращает значение свойства `physics_jitter_fix`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0b5a3f86410dd0"></a>

### `set_max_fps(max_fps: int) → void`

[engine.cpp, строка 87](../source/core/1170774c2121e2.html#f9) · [core_bind.cpp, строка 1922](../source/core/4d5744a7510ae3.html#f221)

Записывает значение свойства `max_fps`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7bc9eb4018c5db"></a>

### `get_max_fps() → int`

[engine.cpp, строка 96](../source/core/1170774c2121e2.html#f10) · [core_bind.cpp, строка 1926](../source/core/4d5744a7510ae3.html#f222)

Возвращает значение свойства `max_fps`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6a08a900a35001"></a>

### `set_time_scale(time_scale: float) → void`

[engine.cpp, строка 131](../source/core/1170774c2121e2.html#f17) · [core_bind.cpp, строка 1942](../source/core/4d5744a7510ae3.html#f226)

Записывает значение свойства `time_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-71d2f6db37dd35"></a>

### `get_time_scale() → float`

[engine.cpp, строка 136](../source/core/1170774c2121e2.html#f18) · [core_bind.cpp, строка 1946](../source/core/4d5744a7510ae3.html#f227)

Возвращает значение свойства `time_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-97aafcbd57b3f6"></a>

### `set_print_to_stdout(enabled: bool) → void`

[engine.cpp, строка 299](../source/core/1170774c2121e2.html#f37) · [core_bind.cpp, строка 2071](../source/core/4d5744a7510ae3.html#f252)

Записывает значение свойства `print_to_stdout`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5c8d5085b79fce"></a>

### `is_printing_to_stdout() → bool`

[engine.cpp, строка 303](../source/core/1170774c2121e2.html#f38) · [core_bind.cpp, строка 2075](../source/core/4d5744a7510ae3.html#f253)

Возвращает значение свойства `print_to_stdout`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aec302ab520f44"></a>

### `set_print_error_messages(enabled: bool) → void`

[engine.cpp, строка 307](../source/core/1170774c2121e2.html#f39) · [core_bind.cpp, строка 2079](../source/core/4d5744a7510ae3.html#f254)

Записывает значение свойства `print_error_messages`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1c08dad7f2ab87"></a>

### `is_printing_error_messages() → bool`

[engine.cpp, строка 311](../source/core/1170774c2121e2.html#f40) · [core_bind.cpp, строка 2083](../source/core/4d5744a7510ae3.html#f255)

Возвращает значение свойства `print_error_messages`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/config/engine.cpp](../source/core/1170774c2121e2.html)
- [core/config/engine.h](../source/core/8abdfb8e8dd13e.html)
- [platform/web/js/engine/engine.js](../source/platform/bccb36a5662f11.html)
