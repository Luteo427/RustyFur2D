# EngineProfiler

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EngineProfiler.xml)

Базовый класс для создания пользовательских профилировщиков.

Этот класс можно использовать для реализации пользовательских профилировщиков, которые могут взаимодействовать с движком и отладчиком редактора.
Для получения дополнительной информации см. [EngineDebugger](type-EngineDebugger.md) и [EditorDebuggerPlugin](type-EditorDebuggerPlugin.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-9929b102544a15"></a>

### `_add_frame(data: Array) → void`

Модификаторы `virtual`

Вызывается при добавлении данных в профилировщик с помощью `EngineDebugger.profiler_add_frame_data`.

<a id="entry-d9767f7092d747"></a>

### `_tick(frame_time: float, process_time: float, physics_time: float, physics_frame_time: float) → void`

Модификаторы `virtual`

Вызывается один раз за каждую итерацию движка, когда активен профайлер с информацией о текущем кадре. Все значения времени указаны в секундах. Более низкие значения соответствуют более быстрому времени обработки и поэтому считаются лучшими.

<a id="entry-b71d85e64ed41f"></a>

### `_toggle(enable: bool, options: Array) → void`

Модификаторы `virtual`

Вызывается при включении/отключении профилировщика вместе с набором `options`.

## Реализация в исходниках

- [core/debugger/engine_profiler.cpp](../source/core/045c5228ea9795.html)
- [core/debugger/engine_profiler.h](../source/core/5f5c0bbab4698d.html)
