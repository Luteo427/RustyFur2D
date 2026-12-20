# GodotInstance

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GodotInstance.xml)

Предоставляет доступ к встроенному экземпляру Godot.

GodotInstance представляет собой запущенный экземпляр Godot, управляемый извне кода, без постоянного цикла main. Он создается с помощью C API `libgodot_create_godot_instance`. В одном процессе может быть создан только один экземпляр.

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-01dcf731a1c97b"></a>

### `focus_in() → void`

[godot_instance.cpp, строка 103](../source/core/243fab6956bbfe.html#f9)

Уведомляет экземпляр о том, что он находится в фокусе.

<a id="entry-cc2938fcd08e47"></a>

### `focus_out() → void`

[godot_instance.cpp, строка 94](../source/core/243fab6956bbfe.html#f8)

Уведомляет экземпляр о том, что он в данный момент не находится в фокусе.

<a id="entry-320ab68c191b72"></a>

### `is_started() → bool`

[godot_instance.cpp, строка 77](../source/core/243fab6956bbfe.html#f5)

Возвращает `true`, если данный экземпляр полностью запущен.

<a id="entry-d10b3583d48a29"></a>

### `iteration() → bool`

[godot_instance.cpp, строка 81](../source/core/243fab6956bbfe.html#f6)

Выполняет одну итерацию основного цикла. Возвращает `true`, если движок пытается завершить работу.

<a id="entry-2888aca4bc8319"></a>

### `pause() → void`

[godot_instance.cpp, строка 112](../source/core/243fab6956bbfe.html#f10)

Уведомляет экземпляр о том, что он будет приостановлен.

<a id="entry-4c48851554373c"></a>

### `resume() → void`

[godot_instance.cpp, строка 121](../source/core/243fab6956bbfe.html#f11)

Уведомляет экземпляр о возобновлении его работы.

<a id="entry-b799017290945f"></a>

### `start() → bool`

[godot_instance.cpp, строка 64](../source/core/243fab6956bbfe.html#f4)

Завершает последовательность запуска данного экземпляра. В случае успеха возвращает `true`.

## Реализация в исходниках

- [core/extension/godot_instance.cpp](../source/core/243fab6956bbfe.html)
