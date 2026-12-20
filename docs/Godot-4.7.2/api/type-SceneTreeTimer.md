# SceneTreeTimer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SceneTreeTimer.xml)

Таймер на один снимок.

Одноразовый таймер, управляемый деревом сцены, который выдает `timeout` по завершении. См. также `SceneTree.create_timer`.
В отличие от [Timer](type-Timer.md), он не требует создания экземпляра узла. Обычно используется для создания одноразового таймера задержки, как в следующем примере:



```gdscript
func some_function():
	print("Таймер запущен.")
	await get_tree().create_timer(1.0).timeout
	print("Таймер закончился.")
```




```csharp
public async Task SomeFunction()
{
	GD.Print("Таймер запущен.");
	await ToSignal(GetTree().CreateTimer(1.0f), SceneTreeTimer.SignalName.Timeout);
	GD.Print("Таймер закончился.");
}
```



Таймер будет разыменован после истечения его времени. Чтобы сохранить таймер, вы можете сохранить ссылку на него. См. [RefCounted](type-RefCounted.md).
**Примечание:** Таймер обрабатывается после всех узлов в текущем кадре, т. е. метод узла `Node._process` будет вызван до таймера (или `Node._physics_process`, если `process_in_physics` в `SceneTree.create_timer` был установлен в `true`).

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Свойства

<a id="entry-c742051799631c"></a>

### `time_left`

Тип `float` · Запись `set_time_left` · Чтение `get_time_left`

Оставшееся время (в секундах).

## Сигналы

<a id="entry-a41707380bb32b"></a>

### `timeout()`

Выдается, когда таймер достигает 0.

## Дополнительные методы в дампе Windows

<a id="entry-50deb083a628e4"></a>

### `set_time_left(time: float) → void`

[scene_tree.cpp, строка 84](../source/scene/83f8f2e5f24950.html#f1)

Записывает значение свойства `time_left`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0c3dab6e3f16f7"></a>

### `get_time_left() → float`

[scene_tree.cpp, строка 88](../source/scene/83f8f2e5f24950.html#f2)

Возвращает значение свойства `time_left`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/main/scene_tree.cpp](../source/scene/83f8f2e5f24950.html)
