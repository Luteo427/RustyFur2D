# BackBufferCopy

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/BackBufferCopy.xml)

Узел, который копирует область экрана в буфер для доступа в коде шейдера.

Узел для буферизации текущего отображаемого экрана. Регион, определенный в узле [BackBufferCopy](type-BackBufferCopy.md), буферизуется содержимым экрана, который он покрывает, или всем экраном в соответствии с `copy_mode`. К нему можно получить доступ в скриптах шейдера с помощью текстуры экрана (т. е. однородного сэмплера с `hint_screen_texture`).
**Примечание:** Поскольку этот узел наследуется от [Node2D](type-Node2D.md) (а не от [Control](type-Control.md)), якоря и поля не будут применяться к дочерним узлам, производным от [Control](type-Control.md). Это может быть проблематично при изменении размера окна. Чтобы избежать этого, добавьте узлы, производные от [Control](type-Control.md), как *родственные* узлы в узел [BackBufferCopy](type-BackBufferCopy.md) вместо того, чтобы добавлять их как дочерние.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Screen-reading shaders](../manual/tutorials/shaders/screen-reading_shaders.html)

## Свойства

<a id="entry-d2d2164851eee4"></a>

### `copy_mode`

Тип `int` · Запись `set_copy_mode` · Чтение `get_copy_mode` · Перечисление `BackBufferCopy.CopyMode` · По умолчанию `1`

Режим буфера.

<a id="entry-19a74bf772bc98"></a>

### `rect`

Тип `Rect2` · Запись `set_rect` · Чтение `get_rect` · По умолчанию `Rect2(-100, -100, 200, 200)`

Область, охватываемая [BackBufferCopy](type-BackBufferCopy.md). Используется только если `copy_mode` равен `COPY_MODE_RECT`.

## Константы и перечисления

<a id="entry-5a8be32058e5ed"></a>

### `COPY_MODE_DISABLED`

Значение `0` · Перечисление `CopyMode`

Отключает режим буферизации. Это означает, что узел [BackBufferCopy](type-BackBufferCopy.md) будет напрямую использовать часть экрана, которую он покрывает.

<a id="entry-680e3e77af4304"></a>

### `COPY_MODE_RECT`

Значение `1` · Перечисление `CopyMode`

[BackBufferCopy](type-BackBufferCopy.md) буферизует прямоугольную область.

<a id="entry-d639b259b5dbcf"></a>

### `COPY_MODE_VIEWPORT`

Значение `2` · Перечисление `CopyMode`

[BackBufferCopy](type-BackBufferCopy.md) буферизует весь экран.

## Дополнительные методы в дампе Windows

<a id="entry-a95f820fefd79a"></a>

### `set_rect(rect: Rect2) → void`

[back_buffer_copy.cpp, строка 66](../source/scene/cc333e83d97b77.html#f4)

Записывает значение свойства `rect`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-80e81a5471ea98"></a>

### `get_rect() → Rect2`

[back_buffer_copy.cpp, строка 72](../source/scene/cc333e83d97b77.html#f5)

Возвращает значение свойства `rect`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fa4854050c45cc"></a>

### `set_copy_mode(copy_mode: enum::BackBufferCopy.CopyMode) → void`

[back_buffer_copy.cpp, строка 76](../source/scene/cc333e83d97b77.html#f6)

Записывает значение свойства `copy_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a8366f519b3ea6"></a>

### `get_copy_mode() → enum::BackBufferCopy.CopyMode`

[back_buffer_copy.cpp, строка 82](../source/scene/cc333e83d97b77.html#f7)

Возвращает значение свойства `copy_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/back_buffer_copy.cpp](../source/scene/cc333e83d97b77.html)
