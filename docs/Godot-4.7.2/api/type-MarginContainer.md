# MarginContainer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MarginContainer.xml)

Контейнер, сохраняющий отступы вокруг своих дочерних элементов управления.

[MarginContainer](type-MarginContainer.md) добавляет регулируемое поле с каждой стороны своих дочерних элементов управления. Поля добавляются вокруг всех дочерних элементов, а не вокруг каждого отдельного. Чтобы управлять полями [MarginContainer](type-MarginContainer.md), используйте свойства темы `margin_*`, перечисленные ниже.
**Примечание:** Размеры полей являются переопределениями темы, а не обычными свойствами. Вот пример того, как изменить их в коде:



```gdscript
# В этом примере кода предполагается, что текущий скрипт расширяет MarginContainer.
var margin_value = 100
add_theme_constant_override("margin_top", margin_value)
add_theme_constant_override("margin_left", margin_value)
add_theme_constant_override("margin_bottom", margin_value)
add_theme_constant_override("margin_right", margin_value)
```




```csharp
// В этом примере кода предполагается, что текущий скрипт расширяет MarginContainer.
int marginValue = 100;
AddThemeConstantOverride("margin_top", marginValue);
AddThemeConstantOverride("margin_left", marginValue);
AddThemeConstantOverride("margin_bottom", marginValue);
AddThemeConstantOverride("margin_right", marginValue);
```

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Containers](../manual/tutorials/ui/gui_containers.html)

## Элементы темы

<a id="entry-2c09f59b13e940"></a>

### `margin_bottom`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Смещение в сторону внутренних прямых дочерних элементов контейнера на указанное количество пикселей от нижнего края.

<a id="entry-a712cdbda41c84"></a>

### `margin_left`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Смещение в сторону внутренних прямых дочерних элементов контейнера на указанное количество пикселей слева.

<a id="entry-8e9299ae61b72c"></a>

### `margin_right`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Смещается в сторону внутренних прямых дочерних элементов контейнера на указанное количество пикселей справа.

<a id="entry-5523bef079a801"></a>

### `margin_top`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Смещение в сторону внутренних прямых дочерних элементов контейнера на указанное количество пикселей сверху.

## Реализация в исходниках

- [scene/gui/margin_container.cpp](../source/scene/d10846ca4fb85c.html)
