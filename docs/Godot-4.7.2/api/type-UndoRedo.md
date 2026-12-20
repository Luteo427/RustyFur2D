# UndoRedo

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/UndoRedo.xml)

Предоставляет высокоуровневый интерфейс для реализации операций отмены и повтора.

Функция UndoRedo работает, регистрируя методы и изменения свойств внутри "действий". Вы можете создать действие, затем предоставить способы его выполнения и отмены с помощью вызовов функций и изменения свойств, а затем зафиксировать действие.
При фиксации действия будут выполнены все методы `do_*`. При использовании метода `undo` будут выполнены методы `undo_*`. Если используется метод `redo`, то снова будут выполнены все методы `do_*`.
Вот пример того, как добавить действие:



```gdscript
var undo_redo = UndoRedo.new()

func do_something():
	pass # Введите здесь свой код.

func undo_something():
	pass # Вставьте сюда код, который отменяет то, что сдел "do_something()".

func _on_my_button_pressed():
	var node = get_node("MyNode2D")
	undo_redo.create_action("Move the node")
	undo_redo.add_do_method(do_something)
	undo_redo.add_undo_method(undo_something)
	undo_redo.add_do_property(node, "position", Vector2(100, 100))
	undo_redo.add_undo_property(node, "position", node.position)
	undo_redo.commit_action()
```




```csharp
private UndoRedo _undoRedo;

public override void _Ready()
{
	_undoRedo = new UndoRedo();
}

public void DoSomething()
{
	// Введите здесь свой код.
}

public void UndoSomething()
{
	// Вставьте сюда код, который отменяет то, что сдел "DoSomething()".
}

private void OnMyButtonPressed()
{
	var node = GetNode<Node2D>("MyNode2D");
	_undoRedo.CreateAction("Move the node");
	_undoRedo.AddDoMethod(new Callable(this, MethodName.DoSomething));
	_undoRedo.AddUndoMethod(new Callable(this, MethodName.UndoSomething));
	_undoRedo.AddDoProperty(node, "position", new Vector2(100, 100));
	_undoRedo.AddUndoProperty(node, "position", node.Position);
	_undoRedo.CommitAction();
}
```



Перед вызовом любого из методов `add_(un)do_*` необходимо сначала вызвать `create_action`. А после этого `commit_action`.
Если вам не нужно регистрировать метод, вы можете не указывать `add_do_method` и `add_undo_method`; то же самое относится и к свойствам. Вы также можете зарегистрировать несколько методов/свойств.
Если вы создаете [EditorPlugin](type-EditorPlugin.md) и хотите интегрировать его в историю отмен редактора, используйте вместо этого [EditorUndoRedoManager](type-EditorUndoRedoManager.md).
Если вы регистрируете несколько свойств/методов, зависящих друг от друга, имейте в виду, что по умолчанию операции отмены вызываются в том же порядке, в котором они были добавлены. Поэтому вместо группировки операций отмены с их операциями отмены лучше сгруппировать do с одной стороны и undo с другой, как показано ниже.



```gdscript
undo_redo.create_action("Add object")

# DO
undo_redo.add_do_method(_create_object)
undo_redo.add_do_method(_add_object_to_singleton)

# UNDO
undo_redo.add_undo_method(_remove_object_from_singleton)
undo_redo.add_undo_method(_destroy_that_object)

undo_redo.commit_action()
```




```csharp
_undo_redo.CreateAction("Add object");

// DO
_undo_redo.AddDoMethod(new Callable(this, MethodName.CreateObject));
_undo_redo.AddDoMethod(new Callable(this, MethodName.AddObjectToSingleton));

// UNDO
_undo_redo.AddUndoMethod(new Callable(this, MethodName.RemoveObjectFromSingleton));
_undo_redo.AddUndoMethod(new Callable(this, MethodName.DestroyThatObject));

_undo_redo.CommitAction();
```

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-b7974f26dbaf90"></a>

### `add_do_method(callable: Callable) → void`

[undo_redo.cpp, строка 148](../source/core/57cd3625e57f63.html#f4)

Зарегистрируйте [Callable](type-Callable.md), который будет вызван при совершении действия.

<a id="entry-dfc84b7b2f2c1f"></a>

### `add_do_property(object: Object, property: StringName, value: Variant) → void`

[undo_redo.cpp, строка 204](../source/core/57cd3625e57f63.html#f6)

Зарегистрируйте `property`, которое изменит свое значение на `value` при выполнении действия.

<a id="entry-e15d8afcc1b3b7"></a>

### `add_do_reference(object: Object) → void`

[undo_redo.cpp, строка 243](../source/core/57cd3625e57f63.html#f8)

Зарегистрируйте ссылку на объект, который будет стерт, если история "do" будет удалена. Это полезно для объектов, добавленных действием "do" и удаленных действием "undo".
Когда история "do" удаляется, если объект является [RefCounted](type-RefCounted.md), он будет без ссылок. В противном случае он будет освобожден. Не используйте для ресурсов.


```
var node = Node2D.new()
undo_redo.create_action("Add node")
undo_redo.add_do_method(add_child.bind(node))
undo_redo.add_do_reference(node)
undo_redo.add_undo_method(remove_child.bind(node))
undo_redo.commit_action()
```

<a id="entry-718d6a5a17e358"></a>

### `add_undo_method(callable: Callable) → void`

[undo_redo.cpp, строка 173](../source/core/57cd3625e57f63.html#f5)

Зарегистрируйте [Callable](type-Callable.md), который будет вызван при отмене действия.

<a id="entry-621ba02ac8ce7c"></a>

### `add_undo_property(object: Object, property: StringName, value: Variant) → void`

[undo_redo.cpp, строка 220](../source/core/57cd3625e57f63.html#f7)

Зарегистрируйте `property`, которое изменит свое значение на `value` при отмене действия.

<a id="entry-2ca212861da415"></a>

### `add_undo_reference(object: Object) → void`

[undo_redo.cpp, строка 257](../source/core/57cd3625e57f63.html#f9)

Зарегистрируйте ссылку на объект, который будет стерт, если история «отмены» будет удалена. Это полезно для объектов, добавленных действием «отменить» и удаленных действием «do».
При удалении истории «отмены», если объект является [RefCounted](type-RefCounted.md), он будет без ссылок. В противном случае он будет освобожден. Не используйте для ресурсов.


```
var node = $Node2D
undo_redo.create_action("Remove node")
undo_redo.add_do_method(remove_child.bind(node))
undo_redo.add_undo_method(add_child.bind(node))
undo_redo.add_undo_reference(node)
undo_redo.commit_action()
```

<a id="entry-f135390bf94912"></a>

### `clear_history(increase_version: bool = true) → void`

[undo_redo.cpp, строка 458](../source/core/57cd3625e57f63.html#f21)

Очистите историю отмены/повтора и связанные ссылки.
Передача `false` в `increase_version` предотвратит увеличение номера версии при очистке истории.

<a id="entry-f989af2d373b13"></a>

### `commit_action(execute: bool = true) → void`

[undo_redo.cpp, строка 313](../source/core/57cd3625e57f63.html#f14)

Зафиксируйте действие. Если `execute` равен `true` (что является значением по умолчанию), все методы/свойства «do» вызываются/устанавливаются при вызове этой функции.

<a id="entry-a304a2987e77bd"></a>

### `create_action(name: String, merge_mode: int = 0, backward_undo_ops: bool = false) → void`

[undo_redo.cpp, строка 90](../source/core/57cd3625e57f63.html#f3)

Аргумент `merge_mode` · Перечисление `UndoRedo.MergeMode`

Создайте новое действие. После того, как это будет вызвано, выполните все вызовы `add_do_method`, `add_undo_method`, `add_do_property` и `add_undo_property`, затем зафиксируйте действие с помощью `commit_action`.
Способ объединения действий определяется `merge_mode`.
Способ упорядочивания операций отмены в действиях определяется `backward_undo_ops`. Когда `backward_undo_ops` равен `false`, параметры отмены упорядочиваются в том же порядке, в котором они были добавлены. Это означает, что первая добавленная операция будет первой отмененной.

<a id="entry-e376ba979671e5"></a>

### `end_force_keep_in_merge_ends() → void`

[undo_redo.cpp, строка 285](../source/core/57cd3625e57f63.html#f11)

Прекращает отмечать операции как подлежащие обработке, даже если действие объединяется с другим в режиме `MERGE_ENDS`. См. `start_force_keep_in_merge_ends`.

<a id="entry-e5b9d400a61208"></a>

### `get_action_name(id: int) → String`

[undo_redo.cpp, строка 452](../source/core/57cd3625e57f63.html#f20)

Получает имя действия из его индекса.

<a id="entry-24279f7d1faa40"></a>

### `get_current_action() → int`

[undo_redo.cpp, строка 446](../source/core/57cd3625e57f63.html#f19)

Получает индекс текущего действия.

<a id="entry-788246cc470e20"></a>

### `get_current_action_name() → String`

[undo_redo.cpp, строка 472](../source/core/57cd3625e57f63.html#f22)

Модификаторы `const`

Получает имя текущего действия, эквивалентно `get_action_name(get_current_action())`.

<a id="entry-a39882469c0eea"></a>

### `get_history_count() → int`

[undo_redo.cpp, строка 440](../source/core/57cd3625e57f63.html#f18)

Возвращает количество элементов в истории.

<a id="entry-eb2b6be38fe557"></a>

### `get_version() → int`

[undo_redo.cpp, строка 496](../source/core/57cd3625e57f63.html#f27)

Модификаторы `const`

Получает версию. Каждый раз, когда фиксируется новое действие, номер версии [UndoRedo](type-UndoRedo.md) автоматически увеличивается.
Это полезно в основном для проверки того, изменилось ли что-то по сравнению с сохраненной версией.

<a id="entry-87a5f45539c4c3"></a>

### `has_redo() → bool`

[undo_redo.cpp, строка 488](../source/core/57cd3625e57f63.html#f25)

Модификаторы `const`

Возвращает `true`, если доступно действие «повторить».

<a id="entry-d28c56fbc210d9"></a>

### `has_undo() → bool`

[undo_redo.cpp, строка 484](../source/core/57cd3625e57f63.html#f24)

Модификаторы `const`

Возвращает `true`, если доступно действие «отменить».

<a id="entry-3a518dd8f62a18"></a>

### `is_committing_action() → bool`

[undo_redo.cpp, строка 309](../source/core/57cd3625e57f63.html#f13)

Модификаторы `const`

Возвращает `true`, если [UndoRedo](type-UndoRedo.md) в данный момент фиксирует действие, т. е. запускает свой метод «do» или изменение свойства (см. `commit_action`).

<a id="entry-4b20d90f3c5a19"></a>

### `redo() → bool`

[undo_redo.cpp, строка 423](../source/core/57cd3625e57f63.html#f16)

Повторяет последнее действие. Возвращает `false`, если не было действия для повтора.

<a id="entry-62bb09c884a404"></a>

### `start_force_keep_in_merge_ends() → void`

[undo_redo.cpp, строка 278](../source/core/57cd3625e57f63.html#f10)

Отмечает следующие операции "do" и "undo" для обработки, даже если действие будет объединено с другим в режиме `MERGE_ENDS`. Возврат к нормальной работе с помощью `end_force_keep_in_merge_ends`.

<a id="entry-31a09966da7537"></a>

### `undo() → bool`

[undo_redo.cpp, строка 427](../source/core/57cd3625e57f63.html#f17)

Отменяет последнее действие. Возвращает `false`, если не было действия для отмены.

## Свойства

<a id="entry-376b18c69c0d38"></a>

### `max_steps`

Тип `int` · Запись `set_max_steps` · Чтение `get_max_steps` · По умолчанию `0`

Максимальное количество шагов, которые можно сохранить в истории отмены/повтора. Если количество сохраненных шагов превышает этот предел, более старые шаги удаляются из истории и больше не могут быть вызваны методом `undo`. Значение `0` или ниже означает отсутствие ограничений.

## Сигналы

<a id="entry-7f15f344a06636"></a>

### `version_changed()`

Вызывается при вызове `undo` или `redo`.

## Константы и перечисления

<a id="entry-b45dc47be4a8a9"></a>

### `MERGE_DISABLE`

Значение `0` · Перечисление `MergeMode`

Делает операции «do»/«отменить» отдельными действиями.

<a id="entry-ed69a14a3deeb3"></a>

### `MERGE_ENDS`

Значение `1` · Перечисление `MergeMode`

Объединяет это действие с предыдущим, если у них одинаковое имя. Сохраняет только операции "отменить" первого действия и операции "do" последнего действия. Полезно для последовательных изменений одного значения.

<a id="entry-843e0f083c61d1"></a>

### `MERGE_ALL`

Значение `2` · Перечисление `MergeMode`

Объединяет это действие с предыдущим, если у них одинаковое имя.

## Дополнительные методы в дампе Windows

<a id="entry-1bc98e5b844404"></a>

### `set_max_steps(max_steps: int) → void`

[undo_redo.cpp, строка 500](../source/core/57cd3625e57f63.html#f28)

Записывает значение свойства `max_steps`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ca96783f5dfee4"></a>

### `get_max_steps() → int`

[undo_redo.cpp, строка 504](../source/core/57cd3625e57f63.html#f29)

Возвращает значение свойства `max_steps`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/object/undo_redo.cpp](../source/core/57cd3625e57f63.html)
- [modules/mono/glue/GodotSharp/GodotSharp/Compat.cs](../source/modules/6813521cedc1d0.html)
