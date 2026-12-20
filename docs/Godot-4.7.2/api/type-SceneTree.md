# SceneTree

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [MainLoop](type-MainLoop.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SceneTree.xml)

Управляет игровым циклом через иерархию узлов.

Как один из самых важных классов, [SceneTree](type-SceneTree.md) управляет иерархией узлов в сцене, а также самими сценами. Узлы можно добавлять, извлекать и удалять. Все дерево сцены (и, следовательно, текущую сцену) можно приостанавливать. Сцены можно загружать, переключать и перезагружать.
Вы также можете использовать [SceneTree](type-SceneTree.md) для организации узлов в **groups**: каждый узел можно добавлять в столько групп, сколько вы хотите создать, например, в группу «enemy». Затем вы можете перебирать эти группы или даже вызывать методы и задавать свойства для всех узлов, принадлежащих любой заданной группе.
[SceneTree](type-SceneTree.md) — это реализация [MainLoop](type-MainLoop.md) по умолчанию, используемая движком, и, таким образом, отвечает за игровой цикл.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [SceneTree](../manual/tutorials/scripting/scene_tree.html)
- [Multiple resolutions](../manual/tutorials/rendering/multiple_resolutions.html)

## Методы

<a id="entry-4cea8ee2a690f7"></a>

### `call_group(group: StringName, method: StringName) → void`

[scene_tree.h, строка 316](../source/scene/cad23b037a2693.html#f5)

Модификаторы `vararg`

Вызывает `method` для каждого узла внутри этого дерева, добавленного в заданную `group`. Вы можете передать аргументы в `method`, указав их в конце вызова этого метода. Узлы, которые не могут вызвать `method` (либо потому, что метод не существует, либо аргументы не совпадают), игнорируются. См. также `set_group` и `notify_group`.
**Примечание:** Этот метод немедленно действует на все выбранные узлы одновременно, что может вызвать подтормаживание в некоторых ситуациях, требующих высокой производительности.
**Примечание:** В C# `method` должен быть в snake_case при ссылке на встроенные методы Godot. Предпочитайте использовать имена, представленные в классе `MethodName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.

<a id="entry-c6aec2529b65f5"></a>

### `call_group_flags(flags: int, group: StringName, method: StringName) → void`

[scene_tree.h, строка 326](../source/scene/cad23b037a2693.html#f6)

Модификаторы `vararg`

Вызывает заданный `method` для каждого узла внутри этого дерева, добавленного в заданную `group`. Используйте `flags` для настройки поведения этого метода (см. `GroupCallFlags`). Дополнительные аргументы для `method` могут быть переданы в конце этого метода. Узлы, которые не могут вызвать `method` (либо потому, что метод не существует, либо аргументы не совпадают), игнорируются.


```
# Вызывает "hide" для всех узлов группы "enemies" в конце кадра и в обратном порядке дерева.
get_tree().call_group_flags(
		SceneTree.GROUP_CALL_DEFERRED | SceneTree.GROUP_CALL_REVERSE,
		"enemies", "hide")
```


**Примечание:** В C# `method` должен быть в snake_case при ссылке на встроенные методы Godot. Предпочитайте использовать имена, представленные в классе `MethodName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.

<a id="entry-8bafa3bee53610"></a>

### `change_scene_to_file(path: String) → int`

[scene_tree.cpp, строка 1703](../source/scene/83f8f2e5f24950.html#f99)

Перечисление результата `Error`

Изменяет текущую сцену на ту, что находится по указанному пути `path`, после загрузки её в [PackedScene](type-PackedScene.md) и создания нового экземпляра.
Возвращает `OK` в случае успеха, `ERR_CANT_OPEN`, если путь `path` не может быть загружен в [PackedScene](type-PackedScene.md), или `ERR_CANT_CREATE`, если сцена не может быть создана.
**Примечание:** Подробности о порядке операций см. в `change_scene_to_node`.

<a id="entry-f2bd51936f1ad7"></a>

### `change_scene_to_node(node: Node) → int`

[scene_tree.cpp, строка 1722](../source/scene/83f8f2e5f24950.html#f101)

Перечисление результата `Error`

Изменяет текущую сцену на указанный [Node](type-Node.md). Полезно, если вы хотите настроить новую сцену перед изменением.
Возвращает `OK` в случае успеха, `ERR_INVALID_PARAMETER`, если `node` равен `null`, или `ERR_UNCONFIGURED`, если `node` уже находится в дереве сцен.
**Примечание:** Операции выполняются в следующем порядке при вызове `change_scene_to_node`:
1. Текущий узел сцены немедленно удаляется из дерева. С этого момента `Node.get_tree`, вызванный для текущей (исходящей) сцены, вернет `null`. `current_scene` также будет равен `null`, поскольку новая сцена еще недоступна.
2. В конце кадра предыдущая текущая сцена, уже удаленная из дерева, будет удалена (освобождена из памяти), а затем новый узел сцены будет добавлен в дерево. `Node.get_tree` и `current_scene` снова будут работать как обычно.
Это гарантирует, что обе сцены не будут выполняться одновременно, при этом предыдущая сцена будет освобождена безопасным способом, аналогичным `Node.queue_free`.
Если вы хотите надежно получить доступ к новой сцене, дождитесь сигнала `scene_changed`.
**Предупреждение:** После использования этого метода [SceneTree](type-SceneTree.md) возьмет на себя управление узлом и автоматически освободит его при повторной смене сцены. Все ссылки на этот узел станут недействительными.

<a id="entry-31758a6e3d70bf"></a>

### `change_scene_to_packed(packed_scene: PackedScene) → int`

[scene_tree.cpp, строка 1713](../source/scene/83f8f2e5f24950.html#f100)

Перечисление результата `Error`

Изменяет текущую сцену на новый экземпляр заданной [PackedScene](type-PackedScene.md) (которая должна быть допустимой).
Возвращает `OK` в случае успеха, `ERR_CANT_CREATE`, если сцена не может быть создана, или `ERR_INVALID_PARAMETER`, если сцена недопустима.
**Примечание:** Подробности о порядке операций см. в `change_scene_to_node`.

<a id="entry-85ed926343bf60"></a>

### `create_timer(time_sec: float, process_always: bool = true, process_in_physics: bool = false, ignore_time_scale: bool = false) → SceneTreeTimer`

[scene_tree.cpp, строка 1768](../source/scene/83f8f2e5f24950.html#f105)

Возвращает новый [SceneTreeTimer](type-SceneTreeTimer.md). По истечении `time_sec` в секундах таймер выдаст `SceneTreeTimer.timeout` и будет автоматически освобожден.
Если `process_always` равен `false`, таймер будет остановлен при установке `SceneTree.paused` в `true`.
Если `process_in_physics` равен `true`, таймер обновится в конце кадра физики, а не кадра процесса.
Если `ignore_time_scale` равен `true`, таймер проигнорирует `Engine.time_scale` и обновится с реальным, прошедшим временем.
Этот метод обычно используется для создания одноразового таймера задержки, как в следующем примере:



```gdscript
func some_function():
	print("начало")
	await get_tree().create_timer(1.0).timeout
	print("конец")
```




```csharp
public async Task SomeFunction()
{
	GD.Print("начало");
	await ToSignal(GetTree().CreateTimer(1.0f), SceneTreeTimer.SignalName.Timeout);
	GD.Print("конец");
}
```



**Примечание:** Таймер всегда обновляется *после* всех узлов в дереве. Метод `Node._process` узла будет вызван до обновления таймера (или `Node._physics_process`, если `process_in_physics` установлен в `true`).

<a id="entry-8354da8bdebbdb"></a>

### `create_tween() → Tween`

[scene_tree.cpp, строка 1780](../source/scene/83f8f2e5f24950.html#f106)

Создает и возвращает новый [Tween](type-Tween.md), обработанный в этом дереве. Tween автоматически запустится на следующем кадре процесса или физическом кадре (в зависимости от его `Tween.TweenProcessMode`).
**Примечание:** [Tween](type-Tween.md), созданный с помощью этого метода, не привязан ни к одному [Node](type-Node.md). Он может продолжать работать до тех пор, пока не останется ничего для анимации. Если вы хотите, чтобы [Tween](type-Tween.md) автоматически уничтожался при освобождении [Node](type-Node.md), используйте `Node.create_tween` или `Tween.bind_node`.

<a id="entry-bbd6bf0361f5fc"></a>

### `get_first_node_in_group(group: StringName) → Node`

[scene_tree.cpp, строка 1594](../source/scene/83f8f2e5f24950.html#f89)

Возвращает первый [Node](type-Node.md), найденный внутри дерева, который был добавлен в заданную `group` в порядке иерархии сцены. Возвращает `null`, если совпадений не найдено. См. также `get_nodes_in_group`.

<a id="entry-3f50cefe1625df"></a>

### `get_frame() → int`

[scene_tree.cpp, строка 1551](../source/scene/83f8f2e5f24950.html#f85)

Модификаторы `const`

Возвращает количество обработанных шагов физического процесса с момента запуска приложения. Это *не* измерение прошедшего времени. См. также `physics_frame`. Количество отрисованных кадров см. в `Engine.get_process_frames`.

<a id="entry-edb964f9a31c0b"></a>

### `get_multiplayer(for_path: NodePath = NodePath("")) → MultiplayerAPI`

[scene_tree.cpp, строка 1812](../source/scene/83f8f2e5f24950.html#f109)

Модификаторы `const`

Ищет [MultiplayerAPI](type-MultiplayerAPI.md), настроенный для указанного пути, если он не существует, он ищет родительские пути, пока не найдет его. Если путь пустой или ничего не найдено, возвращается путь по умолчанию. См. `set_multiplayer`.

<a id="entry-258fb26dca18f2"></a>

### `get_node_count() → int`

[scene_tree.cpp, строка 1645](../source/scene/83f8f2e5f24950.html#f93)

Модификаторы `const`

Возвращает количество узлов внутри этого дерева.

<a id="entry-5313db99b8ccb2"></a>

### `get_node_count_in_group(group: StringName) → int`

[scene_tree.cpp, строка 1584](../source/scene/83f8f2e5f24950.html#f88)

Модификаторы `const`

Возвращает количество узлов, назначенных данной группе.

<a id="entry-ff758050759edb"></a>

### `get_nodes_in_group(group: StringName) → Node[]`

[scene_tree.cpp, строка 1610](../source/scene/83f8f2e5f24950.html#f90)

Возвращает [Array](type-Array.md), содержащий все узлы внутри этого дерева, которые были добавлены в заданную `group`, в порядке иерархии сцены.

<a id="entry-b26d8809e752a9"></a>

### `get_processed_tweens() → Tween[]`

[scene_tree.cpp, строка 1798](../source/scene/83f8f2e5f24950.html#f108)

Возвращает [Array](type-Array.md) существующих в данный момент [Tween](type-Tween.md)-ов в дереве, включая приостановленные твины.

<a id="entry-a7eb000dc83131"></a>

### `has_group(name: StringName) → bool`

[scene_tree.cpp, строка 1579](../source/scene/83f8f2e5f24950.html#f87)

Модификаторы `const`

Возвращает `true`, если узел, добавленный в заданную группу `name`, существует в дереве.

<a id="entry-1411b3ae0859f7"></a>

### `is_accessibility_enabled() → bool`

[scene_tree.cpp, строка 213](../source/scene/83f8f2e5f24950.html#f18)

Модификаторы `const`

Возвращает `true`, если функции доступности включены и обновления информации о доступности активно обрабатываются.

<a id="entry-8d8c51c9c5e96f"></a>

### `is_accessibility_supported() → bool`

[scene_tree.cpp, строка 226](../source/scene/83f8f2e5f24950.html#f19)

Модификаторы `const`

Возвращает `true`, если специальные возможности поддерживаются ОС и включены в настройках проекта.

<a id="entry-905722d460d8b0"></a>

### `notify_group(group: StringName, notification: int) → void`

[scene_tree.cpp, строка 578](../source/scene/83f8f2e5f24950.html#f30)

Вызывает `Object.notification` с заданным `notification` для всех узлов внутри этого дерева, добавленных в `group`. См. также [уведомления Godot](../manual/tutorials/best_practices/godot_notifications.html) и `call_group` и `set_group`.
**Примечание:** Этот метод действует немедленно на все выбранные узлы одновременно, что может вызвать заикание в некоторых ситуациях, требующих высокой производительности.

<a id="entry-bcd4634c00d609"></a>

### `notify_group_flags(call_flags: int, group: StringName, notification: int) → void`

[scene_tree.cpp, строка 454](../source/scene/83f8f2e5f24950.html#f28)

Вызывает `Object.notification` с заданным `notification` для всех узлов внутри этого дерева, добавленных в `group`. Используйте `call_flags` для настройки поведения этого метода (см. `GroupCallFlags`).

<a id="entry-1d1b6a2ace21a5"></a>

### `queue_delete(obj: Object) → void`

[scene_tree.cpp, строка 1638](../source/scene/83f8f2e5f24950.html#f92)

Ставит в очередь указанный `obj` для удаления, вызывая его `Object.free` в конце текущего кадра. Этот метод похож на `Node.queue_free`.

<a id="entry-ab105d04fd48b0"></a>

### `quit(exit_code: int = 0) → void`

[scene_tree.cpp, строка 886](../source/scene/83f8f2e5f24950.html#f43)

Завершает работу приложения в конце текущей итерации с заданным `exit_code`.
По соглашению код выхода `0` указывает на успех, тогда как любой другой код выхода указывает на ошибку. Из соображений переносимости он должен быть между `0` и `125` (включительно).
**Примечание:** На iOS этот метод не работает. Вместо этого, как рекомендуется в [iOS Human Interface Guidelines](https://developer.apple.com/library/archive/qa/qa1561/_index.html), пользователь должен закрывать приложения с помощью кнопки «Домой».

<a id="entry-b59ea324f84a5f"></a>

### `reload_current_scene() → int`

[scene_tree.cpp, строка 1747](../source/scene/83f8f2e5f24950.html#f102)

Перечисление результата `Error`

Перезагружает текущую активную сцену, заменяя `current_scene` новым экземпляром ее исходного [PackedScene](type-PackedScene.md).
Возвращает `OK` в случае успеха, `ERR_UNCONFIGURED`, если `current_scene` не определен, `ERR_CANT_OPEN`, если `current_scene` не может быть загружен в [PackedScene](type-PackedScene.md), или `ERR_CANT_CREATE`, если сцена не может быть создана.

<a id="entry-93444c4f131691"></a>

### `set_group(group: StringName, property: String, value: Variant) → void`

[scene_tree.cpp, строка 582](../source/scene/83f8f2e5f24950.html#f31)

Устанавливает заданное `property` в `value` для всех узлов внутри этого дерева, добавленных в заданную `group`. Узлы, не имеющие `property`, игнорируются. См. также `call_group` и `notify_group`.
**Примечание:** Этот метод немедленно действует на все выбранные узлы одновременно, что может вызвать подтормаживание в некоторых ситуациях, требующих высокой производительности.
**Примечание:** В C# `property` должно быть в snake_case при ссылке на встроенные свойства Godot. Предпочитайте использовать имена, представленные в классе `PropertyName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.

<a id="entry-d6043030c13b6c"></a>

### `set_group_flags(call_flags: int, group: StringName, property: String, value: Variant) → void`

[scene_tree.cpp, строка 516](../source/scene/83f8f2e5f24950.html#f29)

Устанавливает заданное `property` в `value` на всех узлах внутри этого дерева, добавленных в заданную `group`. Узлы, не имеющие `property`, игнорируются. Используйте `call_flags` для настройки поведения этого метода (см. `GroupCallFlags`).
**Примечание:** В C# `property` должно быть в snake_case при ссылке на встроенные свойства Godot. Предпочитайте использовать имена, представленные в классе `PropertyName`, чтобы избежать выделения нового [StringName](type-StringName.md) при каждом вызове.

<a id="entry-53887dbdf53a43"></a>

### `set_multiplayer(multiplayer: MultiplayerAPI, root_path: NodePath = NodePath("")) → void`

[scene_tree.cpp, строка 1841](../source/scene/83f8f2e5f24950.html#f110)

Устанавливает пользовательский [MultiplayerAPI](type-MultiplayerAPI.md) с заданным `root_path` (управляя также относительными подпутями) или переопределяет стандартный, если `root_path` пуст.
**Примечание:** Не нужно настраивать [MultiplayerAPI](type-MultiplayerAPI.md) для подпути, содержащей `root_path`, вложенные пользовательские многопользовательские режимы не допускаются. То есть, если один настроен для `"/root/Foo"`, установка одного для `"/root/Foo/Bar"` приведет к ошибке.
**Примечание:** `set_multiplayer` следует вызывать *до* готовности дочерних узлов в заданном `root_path`. Если многопользовательские узлы, такие как [MultiplayerSpawner](type-MultiplayerSpawner.md) или [MultiplayerSynchronizer](type-MultiplayerSynchronizer.md), добавляются в дерево до установки пользовательского многопользовательского API, они не будут работать.

<a id="entry-022ad3ff34addd"></a>

### `unload_current_scene() → void`

[scene_tree.cpp, строка 1754](../source/scene/83f8f2e5f24950.html#f103)

Если текущая сцена загружена, вызов этого метода выгрузит ее.

## Свойства

<a id="entry-230907b5c55c58"></a>

### `auto_accept_quit`

Тип `bool` · Запись `set_auto_accept_quit` · Чтение `is_auto_accept_quit` · По умолчанию `true`

Если `true`, приложение автоматически принимает запросы на выход.
Для мобильных платформ см. `quit_on_go_back`.

<a id="entry-a8829c939e9ffe"></a>

### `current_scene`

Тип `Node` · Запись `set_current_scene` · Чтение `get_current_scene`

Корневой узел текущей загруженной основной сцены, обычно как прямой потомок `root`. См. также `change_scene_to_file`, `change_scene_to_packed` и `reload_current_scene`.
**Предупреждение:** Установка этого свойства напрямую может не работать так, как ожидается, поскольку она *не* добавляет и не удаляет какие-либо узлы из этого дерева.

<a id="entry-e924ca70b16427"></a>

### `debug_collisions_hint`

Тип `bool` · Запись `set_debug_collisions_hint` · Чтение `is_debugging_collisions_hint` · По умолчанию `false`

Если `true`, формы столкновений будут видны при запуске игры из редактора для целей отладки.
**Примечание:** Это свойство не предназначено для изменения во время выполнения. Изменение значения `debug_collisions_hint` во время выполнения проекта не даст желаемого эффекта.

<a id="entry-4327fcaf26a83d"></a>

### `debug_navigation_hint`

Тип `bool` · Запись `set_debug_navigation_hint` · Чтение `is_debugging_navigation_hint` · По умолчанию `false`

Если `true`, навигационные полигоны будут видны при запуске игры из редактора для целей отладки.
**Примечание:** Это свойство не предназначено для изменения во время выполнения. Изменение значения `debug_navigation_hint` во время выполнения проекта не даст желаемого эффекта.

<a id="entry-a5c4705838ff73"></a>

### `debug_paths_hint`

Тип `bool` · Запись `set_debug_paths_hint` · Чтение `is_debugging_paths_hint` · По умолчанию `false`

Если `true`, кривые от [Path2D](type-Path2D.md) и [Path3D](type-Path3D.md) будут видимы во время работы игры из редактора для откладки.
**Примечание:** Это свойство не изменяемо по время выполнения. Попытки изменить значение `debug_paths_hint` пока проект выполняется не приведёт к желательному эффекту.

<a id="entry-ed8083d2bf20f9"></a>

### `edited_scene_root`

Тип `Node` · Запись `set_edited_scene_root` · Чтение `get_edited_scene_root`

Корень сцены, которая в данный момент редактируется в редакторе. Обычно это прямой потомок `root`.
**Примечание:** Это свойство ничего не делает в сборках релиза.

<a id="entry-2c611ea5f42fde"></a>

### `multiplayer_poll`

Тип `bool` · Запись `set_multiplayer_poll_enabled` · Чтение `is_multiplayer_poll_enabled` · По умолчанию `true`

Если `true` (значение по умолчанию), включает автоматический опрос [MultiplayerAPI](type-MultiplayerAPI.md) для этого SceneTree во время `process_frame`.
Если `false`, вам необходимо вручную вызвать `MultiplayerAPI.poll` для обработки сетевых пакетов и доставки RPC. Это позволяет запускать RPC в другом цикле (например, физика, поток, определенный временной шаг) и для ручной защиты [Mutex](type-Mutex.md) при доступе к [MultiplayerAPI](type-MultiplayerAPI.md) из потоков.

<a id="entry-2ac2b8c94a0a5b"></a>

### `paused`

Тип `bool` · Запись `set_pause` · Чтение `is_paused` · По умолчанию `false`

Если `true`, дерево сцены считается приостановленным. Это приводит к следующему поведению:
- 2D и 3D физика будут остановлены, а также обнаружение столкновений и связанные с ними сигналы.
- В зависимости от `Node.process_mode` каждого узла, их методы обратного вызова `Node._process`, `Node._physics_process` и `Node._input` могут больше не вызываться.

<a id="entry-67df12acf57e32"></a>

### `physics_interpolation`

Тип `bool` · Запись `set_physics_interpolation_enabled` · Чтение `is_physics_interpolation_enabled` · По умолчанию `false`

Если `true`, рендерер будет интерполировать преобразования объектов (как физических, так и не физических) между двумя последними преобразованиями, так что плавное движение будет видно даже тогда, когда физические тики не совпадают с отрисованными кадрами.
Значение этого свойства по умолчанию контролируется `ProjectSettings.physics/common/physics_interpolation`.
**Примечание:** Хотя это глобальная настройка, более точное управление отдельными ветвями [SceneTree](type-SceneTree.md) возможно с помощью `Node.physics_interpolation_mode`.

<a id="entry-0bfa219bfec006"></a>

### `quit_on_go_back`

Тип `bool` · Запись `set_quit_on_go_back` · Чтение `is_quit_on_go_back` · По умолчанию `true`

Если `true`, приложение автоматически завершает работу при возврате назад (например, с помощью системной кнопки «Назад» на Android).
Для обработки кнопки «Назад», когда эта опция отключена, используйте `DisplayServer.WINDOW_EVENT_GO_BACK_REQUEST`.

<a id="entry-02e1a40d65b12b"></a>

### `root`

Тип `Window` · Чтение `get_root`

Корень дерева [Window](type-Window.md). Это самый верхний [Node](type-Node.md) дерева сцены, и он всегда присутствует. Абсолютный [NodePath](type-NodePath.md) всегда начинается с этого узла. Потомки корневого узла могут включать загруженный `current_scene`, а также любой [AutoLoad](../manual/tutorials/scripting/singletons_autoload.html), настроенный в настройках проекта.
**Предупреждение:** Не удаляйте этот узел. Это приведет к нестабильному поведению, за которым последует сбой.

## Сигналы

<a id="entry-abcbb7ae1d3416"></a>

### `node_added(node: Node)`

[scene_tree.cpp, строка 155](../source/scene/83f8f2e5f24950.html#f12)

Выдается, когда `node` входит в это дерево.

<a id="entry-4584ab49ad2693"></a>

### `node_configuration_warning_changed(node: Node)`

Выдается при вызове `Node.update_configuration_warnings` `node`. Выдается только в редакторе.

<a id="entry-727a910e450774"></a>

### `node_removed(node: Node)`

[scene_tree.cpp, строка 159](../source/scene/83f8f2e5f24950.html#f13)

Вызывается, когда `node` покидает это дерево.

<a id="entry-530809ae832711"></a>

### `node_renamed(node: Node)`

[scene_tree.cpp, строка 170](../source/scene/83f8f2e5f24950.html#f14)

Вызывается при изменении `Node.name` `node`.

<a id="entry-ca0d0bf944ab1b"></a>

### `physics_frame()`

Создается непосредственно перед вызовом `Node._physics_process` на каждом узле в этом дереве.

<a id="entry-39c5c8f9c734f0"></a>

### `process_frame()`

Создается непосредственно перед вызовом `Node._process` на каждом узле в этом дереве.

<a id="entry-71ac33d89d600b"></a>

### `scene_changed()`

Выдается после добавления новой сцены в дерево сцен и ее инициализации. Может использоваться для надежного доступа к `current_scene` при смене сцен.


```
# Этот код должен быть внутри автозагрузки.
get_tree().change_scene_to_file(other_scene_path)
await get_tree().scene_changed
print(get_tree().current_scene) # Выводит новую сцену.
```

<a id="entry-df6776b233c582"></a>

### `tree_changed()`

[scene_tree.cpp, строка 151](../source/scene/83f8f2e5f24950.html#f11)

Генерируется каждый раз при изменении иерархии дерева (перемещении, переименовании узлов и т. д.).

<a id="entry-9a83d77f1de8ad"></a>

### `tree_process_mode_changed()`

Выдается при изменении `Node.process_mode` любого узла внутри дерева. Выдается только в редакторе для обновления видимости отключенных узлов.

## Константы и перечисления

<a id="entry-9ef68c24bf4318"></a>

### `GROUP_CALL_DEFAULT`

Значение `0` · Перечисление `GroupCallFlags`

Вызов узлов внутри группы без специального поведения (по умолчанию).

<a id="entry-5b4e65f909efe6"></a>

### `GROUP_CALL_REVERSE`

Значение `1` · Перечисление `GroupCallFlags`

Вызов узлов внутри группы в обратном порядке иерархии дерева (все вложенные дочерние узлы вызываются раньше соответствующих им родительских узлов).

<a id="entry-fb1e4c00cbfb31"></a>

### `GROUP_CALL_DEFERRED`

Значение `2` · Перечисление `GroupCallFlags`

Вызов узлов внутри группы в конце текущего кадра (может быть как кадр процесса, так и физический кадр), аналогично `Object.call_deferred`.

<a id="entry-538da72c9b5850"></a>

### `GROUP_CALL_UNIQUE`

Значение `4` · Перечисление `GroupCallFlags`

Вызывайте узлы внутри группы только один раз, даже если вызов выполняется много раз в одном кадре. Для работы необходимо объединить с `GROUP_CALL_DEFERRED`.
**Примечание:** Различные аргументы не учитываются. Поэтому, когда один и тот же вызов выполняется с разными аргументами, будет выполнен только первый вызов.

## Дополнительные методы в дампе Windows

<a id="entry-7aa5f97ff8a9d2"></a>

### `get_root() → Window`

[scene_tree.cpp, строка 357](../source/scene/83f8f2e5f24950.html#f26)

Возвращает значение свойства `root`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-228ada47bf5be8"></a>

### `is_auto_accept_quit() → bool`

[scene_tree.cpp, строка 951](../source/scene/83f8f2e5f24950.html#f48)

Возвращает значение свойства `auto_accept_quit`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bb9690eda88eff"></a>

### `set_auto_accept_quit(enabled: bool) → void`

[scene_tree.cpp, строка 955](../source/scene/83f8f2e5f24950.html#f49)

Записывает значение свойства `auto_accept_quit`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-958262c4face98"></a>

### `is_quit_on_go_back() → bool`

[scene_tree.cpp, строка 959](../source/scene/83f8f2e5f24950.html#f50)

Возвращает значение свойства `quit_on_go_back`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-18ae04a41a46f3"></a>

### `set_quit_on_go_back(enabled: bool) → void`

[scene_tree.cpp, строка 963](../source/scene/83f8f2e5f24950.html#f51)

Записывает значение свойства `quit_on_go_back`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-92b274f7129ef5"></a>

### `set_debug_collisions_hint(enable: bool) → void`

[scene_tree.cpp, строка 968](../source/scene/83f8f2e5f24950.html#f52) · [scene_tree.h, строка 380](../source/scene/cad23b037a2693.html#f9)

Записывает значение свойства `debug_collisions_hint`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ee875c1ddb0c47"></a>

### `is_debugging_collisions_hint() → bool`

[scene_tree.cpp, строка 972](../source/scene/83f8f2e5f24950.html#f53) · [scene_tree.h, строка 381](../source/scene/cad23b037a2693.html#f10)

Возвращает значение свойства `debug_collisions_hint`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b58fd819ebc81a"></a>

### `set_debug_paths_hint(enable: bool) → void`

[scene_tree.cpp, строка 976](../source/scene/83f8f2e5f24950.html#f54) · [scene_tree.h, строка 383](../source/scene/cad23b037a2693.html#f11)

Записывает значение свойства `debug_paths_hint`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3a8bcd81cf1609"></a>

### `is_debugging_paths_hint() → bool`

[scene_tree.cpp, строка 980](../source/scene/83f8f2e5f24950.html#f55) · [scene_tree.h, строка 384](../source/scene/cad23b037a2693.html#f12)

Возвращает значение свойства `debug_paths_hint`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f812a210d1ca38"></a>

### `set_debug_navigation_hint(enable: bool) → void`

[scene_tree.cpp, строка 984](../source/scene/83f8f2e5f24950.html#f56) · [scene_tree.h, строка 386](../source/scene/cad23b037a2693.html#f13)

Записывает значение свойства `debug_navigation_hint`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4ffe447de24788"></a>

### `is_debugging_navigation_hint() → bool`

[scene_tree.cpp, строка 988](../source/scene/83f8f2e5f24950.html#f57) · [scene_tree.h, строка 387](../source/scene/cad23b037a2693.html#f14)

Возвращает значение свойства `debug_navigation_hint`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-66f47cf3744c70"></a>

### `set_edited_scene_root(scene: Node) → void`

[scene_tree.cpp, строка 1649](../source/scene/83f8f2e5f24950.html#f94)

Записывает значение свойства `edited_scene_root`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8f98380bef6f64"></a>

### `get_edited_scene_root() → Node`

[scene_tree.cpp, строка 1655](../source/scene/83f8f2e5f24950.html#f95)

Возвращает значение свойства `edited_scene_root`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-737eaf201caf52"></a>

### `set_pause(enable: bool) → void`

[scene_tree.cpp, строка 1126](../source/scene/83f8f2e5f24950.html#f69)

Записывает значение свойства `paused`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c31cfc6b81ebaa"></a>

### `is_paused() → bool`

[scene_tree.cpp, строка 1147](../source/scene/83f8f2e5f24950.html#f70)

Возвращает значение свойства `paused`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a5cd4072347e6d"></a>

### `set_physics_interpolation_enabled(enabled: bool) → void`

[scene_tree.cpp, строка 593](../source/scene/83f8f2e5f24950.html#f33)

Записывает значение свойства `physics_interpolation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9820e1a6c13b3c"></a>

### `is_physics_interpolation_enabled() → bool`

[scene_tree.h, строка 460](../source/scene/cad23b037a2693.html#f17)

Возвращает значение свойства `physics_interpolation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ac5e9c893222b7"></a>

### `set_current_scene(child_node: Node) → void`

[scene_tree.cpp, строка 1663](../source/scene/83f8f2e5f24950.html#f96)

Записывает значение свойства `current_scene`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-001c8c42d37aa5"></a>

### `get_current_scene() → Node`

[scene_tree.cpp, строка 1669](../source/scene/83f8f2e5f24950.html#f97)

Возвращает значение свойства `current_scene`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2193ef47cf1fbb"></a>

### `set_multiplayer_poll_enabled(enabled: bool) → void`

[scene_tree.cpp, строка 1881](../source/scene/83f8f2e5f24950.html#f111)

Записывает значение свойства `multiplayer_poll`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1e628f9a4fc1ba"></a>

### `is_multiplayer_poll_enabled() → bool`

[scene_tree.cpp, строка 1886](../source/scene/83f8f2e5f24950.html#f112)

Возвращает значение свойства `multiplayer_poll`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/main/scene_tree.cpp](../source/scene/83f8f2e5f24950.html)
- [scene/main/scene_tree.h](../source/scene/cad23b037a2693.html)
