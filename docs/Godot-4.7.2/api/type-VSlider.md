# VSlider

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Slider](type-Slider.md) → [Range](type-Range.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/VSlider.xml)

Вертикальный ползунок, перемещающийся снизу (мин) вверх (макс).

Вертикальный ползунок, используемый для регулировки значения путем перемещения захвата вдоль вертикальной оси. Это элемент управления на основе [Range](type-Range.md) и идет снизу (мин.) вверх (макс.). Обратите внимание, что это направление противоположно направлению [VScrollBar](type-VScrollBar.md).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-334fd647ff02d8"></a>

### `size_flags_horizontal`

Тип `int` · Запись `set_h_size_flags` · Чтение `get_h_size_flags` · Переопределяет `Control` · Перечисление `Control.SizeFlags` · Битовая маска `true` · По умолчанию `0`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для VSlider.

Сообщает родительским узлам [Container](type-Container.md), как они должны изменить размер и разместить узел на оси X. Используйте комбинацию констант `SizeFlags`, чтобы изменить флаги. Посмотрите константы, чтобы узнать, что делает каждая из них.

<a id="entry-e89628ccaf1ae6"></a>

### `size_flags_vertical`

Тип `int` · Запись `set_v_size_flags` · Чтение `get_v_size_flags` · Переопределяет `Control` · Перечисление `Control.SizeFlags` · Битовая маска `true` · По умолчанию `1`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для VSlider.

Сообщает родительским узлам [Container](type-Container.md), как они должны изменить размер и разместить узел на оси Y. Используйте комбинацию констант `SizeFlags`, чтобы изменить флаги. Посмотрите константы, чтобы узнать, что делает каждая из них.

## Реализация в исходниках

- [scene/gui/slider.h](../source/scene/5e00be351a806a.html)
