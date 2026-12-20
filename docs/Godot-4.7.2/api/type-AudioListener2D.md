# AudioListener2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioListener2D.xml)

Переопределяет местоположение, откуда слышны звуки.

После добавления в дерево сцены и включения с помощью `make_current` этот узел переопределит местоположение, из которого слышны звуки. Текущим может быть только один [AudioListener2D](type-AudioListener2D.md). Использование `make_current` отключит предыдущий [AudioListener2D](type-AudioListener2D.md).
Если в текущем [Viewport](type-Viewport.md) нет активного [AudioListener2D](type-AudioListener2D.md), центр экрана будет использоваться в качестве точки прослушивания звука. [AudioListener2D](type-AudioListener2D.md) должен находиться внутри [SceneTree](type-SceneTree.md) для работы.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-42d6de23dfe467"></a>

### `clear_current() → void`

[audio_listener_2d.cpp, строка 95](../source/scene/67ed8e5d785d8e.html#f5)

Отключает [AudioListener2D](type-AudioListener2D.md). Если он не установлен как текущий, этот метод не будет иметь никакого эффекта.

<a id="entry-89d63b612c598d"></a>

### `is_current() → bool`

[audio_listener_2d.cpp, строка 103](../source/scene/67ed8e5d785d8e.html#f6)

Модификаторы `const`

Возвращает `true`, если этот [AudioListener2D](type-AudioListener2D.md) в данный момент активен.

<a id="entry-e8366c52d808f1"></a>

### `make_current() → void`

[audio_listener_2d.cpp, строка 87](../source/scene/67ed8e5d785d8e.html#f4)

Делает [AudioListener2D](type-AudioListener2D.md) активным, устанавливая его в качестве точки прослушивания звуков. Если уже есть другой активный [AudioListener2D](type-AudioListener2D.md), он будет отключен.
Этот метод не будет иметь эффекта, если [AudioListener2D](type-AudioListener2D.md) не добавлен в [SceneTree](type-SceneTree.md).

## Реализация в исходниках

- [scene/2d/audio_listener_2d.cpp](../source/scene/67ed8e5d785d8e.html)
