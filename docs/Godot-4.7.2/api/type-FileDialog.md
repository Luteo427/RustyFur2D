# FileDialog

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ConfirmationDialog](type-ConfirmationDialog.md) → [AcceptDialog](type-AcceptDialog.md) → [Window](type-Window.md) → [Viewport](type-Viewport.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/FileDialog.xml)

Диалоговое окно для выбора файлов или каталогов в файловой системе.

[FileDialog](type-FileDialog.md) — это предустановленный диалог, используемый для выбора файлов и каталогов в файловой системе. Он поддерживает маски фильтров. [FileDialog](type-FileDialog.md) автоматически устанавливает заголовок окна в соответствии с `file_mode`. Если вы хотите использовать пользовательский заголовок, отключите эту функцию, установив `mode_overrides_title` в `false`.
**Примечание:** [FileDialog](type-FileDialog.md) по умолчанию невидим. Чтобы сделать его видимым, вызовите один из методов `popup_*` из [Window](type-Window.md) узла, например, `Window.popup_centered_clamped`.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-49e6623f7759fc"></a>

### `add_filter(filter: String, description: String = "", mime_type: String = "") → void`

[file_dialog.cpp, строка 1269](../source/scene/f6f1046a5f5c2c.html#f49)

Добавляет в [FileDialog](type-FileDialog.md) параметр расширения файла, разделённого запятыми `filter`, и параметр MIME-типа, разделённого запятыми `mime_type`, с необязательным параметром `description`, который ограничивает выбор файлов.
Параметр `filter` должен иметь вид `"filename.extension"`, где имя файла и расширение могут быть `*` для соответствия любой строке. Фильтры, начинающиеся с `.` (т.е. пустые имена файлов), не допускаются.
Например, `filter` со значением `"*.png, *.jpg"`, `mime_type` со значением `image/png, image/jpeg` и `description` со значением `"Images"` приведёт к тексту фильтра "Images (*.png, *.jpg)".
**Примечание:** Встроенные диалоговые окна выбора файлов и диалоговые окна выбора файлов Windows поддерживают только расширения файлов, в то время как диалоговые окна выбора файлов Android, Linux и macOS также поддерживают типы MIME.

<a id="entry-163aac5b422e12"></a>

### `add_option(name: String, values: PackedStringArray, default_value_index: int) → void`

[file_dialog.cpp, строка 2075](../source/scene/f6f1046a5f5c2c.html#f107)

Добавляет дополнительный [OptionButton](type-OptionButton.md) в диалоговое окно файла. Если `values` пусто, вместо него добавляется [CheckBox](type-CheckBox.md).
`default_value_index` должен быть индексом значения в `values`. Если `values` пусто, он должен быть либо `1` (отмечено), либо `0` (не отмечено).

<a id="entry-1418a84123d6de"></a>

### `clear_filename_filter() → void`

[file_dialog.cpp, строка 1239](../source/scene/f6f1046a5f5c2c.html#f45)

Очистить фильтр по именам файлов.

<a id="entry-ef856d6121a0a5"></a>

### `clear_filters() → void`

[file_dialog.cpp, строка 1263](../source/scene/f6f1046a5f5c2c.html#f48)

Очистите все добавленные фильтры в диалоговом окне.

<a id="entry-971acb6f745ec7"></a>

### `deselect_all() → void`

[file_dialog.cpp, строка 615](../source/scene/f6f1046a5f5c2c.html#f26)

Очистить все выбранные элементы в диалоговом окне.

<a id="entry-1a09e5c4f61b08"></a>

### `get_favorite_list() → PackedStringArray`

[file_dialog.cpp, строка 1477](../source/scene/f6f1046a5f5c2c.html#f69)

Модификаторы `static`

Возвращает список избранных каталогов, который используется всеми узлами [FileDialog](type-FileDialog.md). Полезен для хранения списка избранных каталогов между сессиями проекта. Этот метод может быть вызван только из основного потока.

<a id="entry-80ca1f6272464e"></a>

### `get_line_edit() → LineEdit`

[file_dialog.h, строка 469](../source/scene/a698233517abfa.html#f19)

Возвращает LineEdit для выбранного файла.
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любой из его дочерних элементов, используйте их свойство `CanvasItem.visible`.

<a id="entry-3a035b476afc70"></a>

### `get_option_default(option: int) → int`

[file_dialog.cpp, строка 2025](../source/scene/f6f1046a5f5c2c.html#f103)

Модификаторы `const`

Возвращает индекс значения по умолчанию для [OptionButton](type-OptionButton.md) или [CheckBox](type-CheckBox.md) с индексом `option`.

<a id="entry-4a0c7ed75e631f"></a>

### `get_option_name(option: int) → String`

[file_dialog.cpp, строка 2015](../source/scene/f6f1046a5f5c2c.html#f101)

Модификаторы `const`

Возвращает имя [OptionButton](type-OptionButton.md) или [CheckBox](type-CheckBox.md) с индексом `option`.

<a id="entry-fc814c50159918"></a>

### `get_option_values(option: int) → PackedStringArray`

[file_dialog.cpp, строка 2020](../source/scene/f6f1046a5f5c2c.html#f102)

Модификаторы `const`

Возвращает массив значений [OptionButton](type-OptionButton.md) с индексом `option`.

<a id="entry-362d00f755f784"></a>

### `get_recent_list() → PackedStringArray`

[file_dialog.cpp, строка 1506](../source/scene/f6f1046a5f5c2c.html#f71)

Модификаторы `static`

Возвращает список недавно открытых каталогов, который используется всеми узлами [FileDialog](type-FileDialog.md). Полезен для хранения списка недавно открытых каталогов между сессиями проекта. Этот метод может быть вызван только из основного потока.

<a id="entry-a2cab38ab0c224"></a>

### `get_selected_options() → Dictionary`

[file_dialog.cpp, строка 2011](../source/scene/f6f1046a5f5c2c.html#f100)

Модификаторы `const`

Возвращает [Dictionary](type-Dictionary.md) с выбранными значениями дополнительных [OptionButton](type-OptionButton.md) и/или [CheckBox](type-CheckBox.md). Ключи [Dictionary](type-Dictionary.md) — это имена, а значения — это выбранные индексы значений.

<a id="entry-e32e6de61562e9"></a>

### `get_vbox() → VBoxContainer`

[file_dialog.h, строка 468](../source/scene/a698233517abfa.html#f18)

Возвращает вертикальный контейнер диалога, в него можно добавлять пользовательские элементы управления.
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любой из его дочерних элементов, используйте их свойство `CanvasItem.visible`.
**Примечание:** Изменения этого узла игнорируются собственными файловыми диалогами, используйте `add_option` для добавления пользовательских элементов в диалог.

<a id="entry-375e208474de1e"></a>

### `invalidate() → void`

[file_dialog.cpp, строка 1566](../source/scene/f6f1046a5f5c2c.html#f75)

Аннулирует и обновляет список содержимого этого диалогового окна.
**Примечание:** Этот метод ничего не делает с собственными диалоговыми окнами выбора файла.

<a id="entry-ea06c16203852b"></a>

### `is_customization_flag_enabled(flag: int) → bool`

[file_dialog.cpp, строка 1530](../source/scene/f6f1046a5f5c2c.html#f73)

Модификаторы `const`

Аргумент `flag` · Перечисление `FileDialog.Customization`

Возвращает `true`, если указанный `flag` включен.

<a id="entry-3a533c1316099e"></a>

### `popup_file_dialog() → void`

[file_dialog.cpp, строка 55](../source/scene/f6f1046a5f5c2c.html#f0)

Отображает диалоговое окно выбора файла ([FileDialog](type-FileDialog.md)) с использованием размера и положения по умолчанию для диалоговых окон выбора файлов и выбирает имя файла, если есть текущий файл.

<a id="entry-c261fc3aea103f"></a>

### `set_customization_flag_enabled(flag: int, enabled: bool) → void`

[file_dialog.cpp, строка 1521](../source/scene/f6f1046a5f5c2c.html#f72)

Аргумент `flag` · Перечисление `FileDialog.Customization`

Устанавливает указанный параметр настройки `flag`, позволяющий настраивать функции, доступные в этом [FileDialog](type-FileDialog.md).

<a id="entry-9db21009e589b8"></a>

### `set_favorite_list(favorites: PackedStringArray) → void`

[file_dialog.cpp, строка 1463](../source/scene/f6f1046a5f5c2c.html#f68)

Модификаторы `static`

Задает список избранных каталогов, который используется всеми узлами [FileDialog](type-FileDialog.md). Полезен для восстановления списка избранных, сохраненного с помощью `get_favorite_list`. Этот метод можно вызывать только из основного потока.
**Примечание:** [FileDialog](type-FileDialog.md) будет обновлять свой внутренний [ItemList](type-ItemList.md) избранных каталогов при изменении его видимости. Обязательно вызовите этот метод раньше, если хотите, чтобы ваши изменения вступили в силу.

<a id="entry-5d95d9c44950c5"></a>

### `set_get_icon_callback(callback: Callable) → void`

[file_dialog.cpp, строка 2313](../source/scene/f6f1046a5f5c2c.html#f117)

Модификаторы `static`

Задает функцию обратного вызова, используемую узлами [FileDialog](type-FileDialog.md) для получения значка файла при использовании режима `DISPLAY_LIST`. Функция обратного вызова должна принимать один аргумент [String](type-String.md) (путь к файлу) и возвращать объект [Texture2D](type-Texture2D.md). Если возвращается недопустимая текстура, вместо нее будет использоваться значок из файла [theme_item].

<a id="entry-fe41c6d24f90c1"></a>

### `set_get_thumbnail_callback(callback: Callable) → void`

[file_dialog.cpp, строка 2317](../source/scene/f6f1046a5f5c2c.html#f118)

Модификаторы `static`

Задает функцию обратного вызова, используемую узлами [FileDialog](type-FileDialog.md) для получения значка файла при использовании режима `DISPLAY_THUMBNAILS`. Функция обратного вызова должна принимать один аргумент [String](type-String.md) (путь к файлу) и возвращать [Texture2D](type-Texture2D.md). Если возвращается недопустимая текстура, вместо нее будет использоваться значок `file_thumbnail`.
Миниатюры обычно более сложные и могут загружаться некоторое время. Чтобы избежать задержки приложения, можно использовать [ImageTexture](type-ImageTexture.md) для асинхронного создания миниатюры.


```
func _ready():
	FileDialog.set_get_thumbnail_callback(thumbnail_method)

func thumbnail_method(path):
	var image_texture = ImageTexture.new()
	make_thumbnail_async(path, image_texture)
	return image_texture

func make_thumbnail_async(path, image_texture):
	var thumbnail_texture = await generate_thumbnail(path) # Метод, генерирующий миниатюру.
	image_texture.set_image(thumbnail_texture.get_image())
```

<a id="entry-5c2ca1a98ff46e"></a>

### `set_option_default(option: int, default_value_index: int) → void`

[file_dialog.cpp, строка 2059](../source/scene/f6f1046a5f5c2c.html#f106)

Устанавливает индекс значения по умолчанию для [OptionButton](type-OptionButton.md) или [CheckBox](type-CheckBox.md) с индексом `option`.

<a id="entry-06a0fa6e3c4324"></a>

### `set_option_name(option: int, name: String) → void`

[file_dialog.cpp, строка 2030](../source/scene/f6f1046a5f5c2c.html#f104)

Задает имя [OptionButton](type-OptionButton.md) или [CheckBox](type-CheckBox.md) с индексом `option`.

<a id="entry-e082711039c06e"></a>

### `set_option_values(option: int, values: PackedStringArray) → void`

[file_dialog.cpp, строка 2042](../source/scene/f6f1046a5f5c2c.html#f105)

Устанавливает значения параметров [OptionButton](type-OptionButton.md) с индексом `option`.

<a id="entry-6d9f9e85832d08"></a>

### `set_recent_list(recents: PackedStringArray) → void`

[file_dialog.cpp, строка 1492](../source/scene/f6f1046a5f5c2c.html#f70)

Модификаторы `static`

Задает список недавно открытых каталогов, который используется всеми узлами [FileDialog](type-FileDialog.md). Полезно для восстановления списка недавно открытых каталогов, сохраненного с помощью `set_recent_list`. Этот метод можно вызывать только из основного потока.
**Примечание:** [FileDialog](type-FileDialog.md) будет обновлять свой внутренний [ItemList](type-ItemList.md) недавно открытых каталогов при изменении его видимости. Обязательно вызовите этот метод раньше, если хотите, чтобы ваши изменения вступили в силу.

## Свойства

<a id="entry-c04d02144e6037"></a>

### `access`

Тип `int` · Запись `set_access` · Чтение `get_access` · Перечисление `FileDialog.Access` · По умолчанию `0`

Область доступа к файловой системе.
**Предупреждение:** В веб-сборках FileDialog не может получить доступ к файловой системе хоста. В изолированных средах Linux и macOS `use_native_dialog` автоматически используется для разрешения ограниченного доступа к файловой системе хоста.

<a id="entry-b1dff000507483"></a>

### `current_dir`

Тип `String` · Запись `set_current_dir` · Чтение `get_current_dir`

Текущий рабочий каталог диалога файлов.
**Примечание:** Для собственных диалогов файлов это свойство рассматривается только как подсказка и может не учитываться определенными реализациями ОС.

<a id="entry-8bf2e0f4b29955"></a>

### `current_file`

Тип `String` · Запись `set_current_file` · Чтение `get_current_file`

Текущий выбранный файл в диалоговом окне.

<a id="entry-dd7a65a8234f90"></a>

### `current_path`

Тип `String` · Запись `set_current_path` · Чтение `get_current_path`

Текущий выбранный путь к файлу в диалоговом окне.

<a id="entry-efd940ec48e538"></a>

### `deleting_enabled`

Тип `bool` · Запись `set_customization_flag_enabled` · Чтение `is_customization_flag_enabled` · По умолчанию `true`

Если `true`, в контекстном меню отобразится опция «Удалить», позволяющая перемещать файлы и папки в корзину.

<a id="entry-b9b44fcf98098d"></a>

### `dialog_hide_on_ok`

Тип `bool` · Запись `set_hide_on_ok` · Чтение `get_hide_on_ok` · Переопределяет `AcceptDialog` · По умолчанию `false`

Свойство унаследовано от [AcceptDialog](type-AcceptDialog.md). Здесь приведено значение для FileDialog.

Если `true`, диалоговое окно будет скрыто при нажатии кнопки OK. Вы можете установить значение в `false` если хотите, например, сделать проверку ввода при получении сигнала `confirmed`, и обработать сокрытие диалога в своей собственной логике.
**Примечание:** Некоторые узлы, производные от этого класса, могут иметь другое значение по умолчанию, и потенциально их собственная встроенная логика переопределяет этот параметр. Например, [FileDialog](type-FileDialog.md) имеет значение по умолчанию `false` и собственный код проверки ввода, который вызывается при нажатии кнопки OK, который в конечном итоге скрывает диалог, если ввод является допустимым. Как таковое, это свойство не может быть использовано в [FileDialog](type-FileDialog.md) для отключения скрытия диалога при нажатии OK.

<a id="entry-f91a0644af0ff9"></a>

### `display_mode`

Тип `int` · Запись `set_display_mode` · Чтение `get_display_mode` · Перечисление `FileDialog.DisplayMode` · По умолчанию `0`

Режим отображения списка файлов диалога.

<a id="entry-b22e00b8a34f1d"></a>

### `favorites_enabled`

Тип `bool` · Запись `set_customization_flag_enabled` · Чтение `is_customization_flag_enabled` · По умолчанию `true`

Если `true`, то на левой стороне диалогового окна отображаются кнопка переключения избранного и список избранного.

<a id="entry-8100138eb16771"></a>

### `file_filter_toggle_enabled`

Тип `bool` · Запись `set_customization_flag_enabled` · Чтение `is_customization_flag_enabled` · По умолчанию `true`

Если `true`, отображается кнопка переключения фильтра файлов.

<a id="entry-9e6d770f481a74"></a>

### `file_mode`

Тип `int` · Запись `set_file_mode` · Чтение `get_file_mode` · Перечисление `FileDialog.FileMode` · По умолчанию `4`

Режим открытия или сохранения диалогового окна, который влияет на поведение выбора.

<a id="entry-8537dafd28f03d"></a>

### `file_sort_options_enabled`

Тип `bool` · Запись `set_customization_flag_enabled` · Чтение `is_customization_flag_enabled` · По умолчанию `true`

Если `true`, показывает кнопку параметров сортировки файлов.

<a id="entry-57d21c9fccfc27"></a>

### `filename_filter`

Тип `String` · Запись `set_filename_filter` · Чтение `get_filename_filter` · По умолчанию `""`

Фильтр для имен файлов (без учета регистра). Если задана непустая строка, будут показаны только файлы, содержащие подстроку. `filename_filter` может редактироваться пользователем с помощью кнопки фильтра в верхней части диалогового окна файла.
См. также `filters`, которые следует использовать для ограничения типов файлов, которые можно выбрать, вместо `filename_filter`, который должен устанавливаться пользователем.

<a id="entry-c83d7c5d2201dc"></a>

### `filters`

Тип `PackedStringArray` · Запись `set_filters` · Чтение `get_filters` · По умолчанию `PackedStringArray()`

Доступные фильтры по типам файлов. Каждая строка фильтра в массиве должна быть отформатирована следующим образом: `*.png,*.jpg,*.jpeg;Файлы изображений;image/png,image/jpeg`. Текст описания фильтра является необязательным и может быть опущен. Расширения файлов и MIME-типы всегда должны быть указаны.
**Примечание:** Встроенные диалоговые окна выбора файлов и диалоговые окна выбора файлов Windows поддерживают только расширения файлов, в то время как диалоговые окна выбора файлов Android, Linux и macOS также поддерживают MIME-типы.

<a id="entry-1d1e1b0391d82b"></a>

### `folder_creation_enabled`

Тип `bool` · Запись `set_customization_flag_enabled` · Чтение `is_customization_flag_enabled` · По умолчанию `true`

Если `true`, отобразится кнопка для создания новых каталогов (при использовании `FILE_MODE_OPEN_DIR`, `FILE_MODE_OPEN_ANY` или `FILE_MODE_SAVE_FILE`), а в контекстном меню появится опция "Новая папка...".

<a id="entry-9d0f7bfa2f34d9"></a>

### `hidden_files_toggle_enabled`

Тип `bool` · Запись `set_customization_flag_enabled` · Чтение `is_customization_flag_enabled` · По умолчанию `true`

Если `true`, отображается кнопка переключения скрытых файлов.

<a id="entry-2785e5c327e9be"></a>

### `layout_toggle_enabled`

Тип `bool` · Запись `set_customization_flag_enabled` · Чтение `is_customization_flag_enabled` · По умолчанию `true`

Если `true`, отображаются кнопки переключения макета (список/миниатюры).

<a id="entry-91df90cb55a7da"></a>

### `mode_overrides_title`

Тип `bool` · Запись `set_mode_overrides_title` · Чтение `is_mode_overriding_title` · По умолчанию `true`

Если `true`, изменение свойства `file_mode` соответствующим образом установит заголовок окна (например, установка `file_mode` на `FILE_MODE_OPEN_FILE` изменит заголовок окна на «Открыть файл»).

<a id="entry-0ff0bb19993591"></a>

### `option_count`

Тип `int` · Запись `set_option_count` · Чтение `get_option_count` · По умолчанию `0`

Количество дополнительных [OptionButton](type-OptionButton.md) и [CheckBox](type-CheckBox.md)-ов в диалоговом окне.

<a id="entry-1863bf0d87606b"></a>

### `option_{index}/default`

Тип `int` · По умолчанию `0`

Значение по умолчанию для параметра в `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. option_count - 1`.

<a id="entry-ff68d8fa070da8"></a>

### `option_{index}/name`

Тип `String` · По умолчанию `""`

Название опции по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. option_count - 1`.

<a id="entry-2cb18d6936692a"></a>

### `option_{index}/values`

Тип `PackedStringArray` · По умолчанию `PackedStringArray()`

Список значений для параметра по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. option_count - 1`.

<a id="entry-d11fdd4ab8d733"></a>

### `overwrite_warning_enabled`

Тип `bool` · Запись `set_customization_flag_enabled` · Чтение `is_customization_flag_enabled` · По умолчанию `true`

Если `true`, то [FileDialog](type-FileDialog.md) предупредит пользователя перед перезаписью файлов в режиме сохранения.

<a id="entry-e2ce9d0a0f331c"></a>

### `recent_list_enabled`

Тип `bool` · Запись `set_customization_flag_enabled` · Чтение `is_customization_flag_enabled` · По умолчанию `true`

Если `true`, отображает список последних каталогов в левой части диалогового окна.

<a id="entry-67b53990b3b568"></a>

### `root_subfolder`

Тип `String` · Запись `set_root_subfolder` · Чтение `get_root_subfolder` · По умолчанию `""`

Если не пусто, указанная подпапка будет «корневой» для этого [FileDialog](type-FileDialog.md), т. е. пользователь не сможет перейти в ее родительский каталог.
**Примечание:** Это свойство игнорируется для собственных файловых диалогов.

<a id="entry-4b9623bb3857f0"></a>

### `show_hidden_files`

Тип `bool` · Запись `set_show_hidden_files` · Чтение `is_showing_hidden_files` · По умолчанию `false`

Если `true`, диалоговое окно покажет скрытые файлы.
**Примечание:** Это свойство игнорируется собственными диалоговыми окнами файлов на Android и Linux.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector2i` · Запись `set_size` · Чтение `get_size` · Переопределяет `Window` · По умолчанию `Vector2i(640, 360)`

Свойство унаследовано от [Window](type-Window.md). Здесь приведено значение для FileDialog.

Размер окна в пикселях. См. также `content_scale_size`, который не задает физический размер окна, но влияет на то, как работает масштабирование относительно текущего `content_scale_mode`.

<a id="entry-bec99cf984c07b"></a>

### `title`

Тип `String` · Запись `set_title` · Чтение `get_title` · Переопределяет `Window` · По умолчанию `"Save a File"`

Свойство унаследовано от [Window](type-Window.md). Здесь приведено значение для FileDialog.

Заголовок окна. Если [Window](type-Window.md) является собственным, стили заголовка, заданные в [Theme](type-Theme.md), не будут иметь никакого эффекта.

<a id="entry-24c1dc4feabcd9"></a>

### `use_native_dialog`

Тип `bool` · Запись `set_use_native_dialog` · Чтение `get_use_native_dialog` · По умолчанию `false`

Если `true` и если это поддерживается текущим [DisplayServer](type-DisplayServer.md), вместо пользовательского диалогового окна будет использоваться собственное диалоговое окно ОС.
**Примечание:** На Android это поддерживается только при использовании `ACCESS_FILESYSTEM`. Для режимов доступа `ACCESS_RESOURCES` и `ACCESS_USERDATA` система будет использовать пользовательское диалоговое окно FileDialog.
**Примечание:** В Linux и macOS изолированные приложения всегда используют собственные диалоговые окна для доступа к файловой системе хоста.
**Примечание:** В macOS изолированные приложения сохраняют закладки с ограниченным доступом, чтобы сохранить доступ к открытым папкам в нескольких сессиях. Используйте `OS.get_granted_permissions`, чтобы получить список сохраненных закладок.
**Примечание:** Собственные диалоговые окна изолированы от базового процесса, свойства диалогового окна файла нельзя изменить после его отображения.
**Примечание:** Это свойство игнорируется в [EditorFileDialog](type-EditorFileDialog.md).

## Элементы темы

<a id="entry-ded43fe7fed7d3"></a>

### `file_disabled_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 0.25)`

Цветовой оттенок для отключенных файлов (когда [FileDialog](type-FileDialog.md) используется в режиме открытой папки).

<a id="entry-46818925564f0a"></a>

### `file_icon_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цветовая модуляция, примененная к значку файла.

<a id="entry-12cdcc23be7a87"></a>

### `folder_icon_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цветовая модуляция, примененная к значку папки.

<a id="entry-c1015f384a24b8"></a>

### `thumbnail_size`

Категория темы `constant` · Тип `int` · По умолчанию `64`

Размер миниатюрных значков, когда включен `DISPLAY_THUMBNAILS`.

<a id="entry-6f4a468ddebea6"></a>

### `back_folder`

Категория темы `icon` · Тип `Texture2D`

Пользовательский значок для стрелки «назад».

<a id="entry-abc46c77e5780d"></a>

### `create_folder`

Категория темы `icon` · Тип `Texture2D`

Пользовательский значок для кнопки создания папки.

<a id="entry-fa1bdfc85156fb"></a>

### `favorite`

Категория темы `icon` · Тип `Texture2D`

Пользовательский значок для кнопки избранной папки.

<a id="entry-a7ed6f32aa5671"></a>

### `favorite_down`

Категория темы `icon` · Тип `Texture2D`

Пользовательский значок для кнопки перемещения вниз по избранной записи.

<a id="entry-45379fb8ed4491"></a>

### `favorite_up`

Категория темы `icon` · Тип `Texture2D`

Пользовательский значок для кнопки перемещения избранной записи вверх.

<a id="entry-a0e532097434ff"></a>

### `file`

Категория темы `icon` · Тип `Texture2D`

Пользовательский значок для файлов.

<a id="entry-e98dd1520e436d"></a>

### `file_thumbnail`

Категория темы `icon` · Тип `Texture2D`

Значок для файлов в режиме миниатюр.

<a id="entry-d979ff2ea976c7"></a>

### `folder`

Категория темы `icon` · Тип `Texture2D`

Пользовательский значок для папок.

<a id="entry-92d4aae04e2146"></a>

### `folder_thumbnail`

Категория темы `icon` · Тип `Texture2D`

Значок для папок в режиме миниатюр.

<a id="entry-56f1aaf15ce89f"></a>

### `forward_folder`

Категория темы `icon` · Тип `Texture2D`

Пользовательский значок для стрелки "вперед".

<a id="entry-f3d5d2de3e6d5e"></a>

### `list_mode`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки, включающей режим списка.

<a id="entry-08f72fc7576928"></a>

### `menu_copy_path`

Категория темы `icon` · Тип `Texture2D`

Значок для пункта контекстного меню «Копировать путь».

<a id="entry-57c0f9e914dfc2"></a>

### `menu_delete`

Категория темы `icon` · Тип `Texture2D`

Значок для пункта контекстного меню «Удалить».

<a id="entry-9ea0c887c063b2"></a>

### `menu_new_folder`

Категория темы `icon` · Тип `Texture2D`

Значок для пункта контекстного меню "Создать папку...". Обычно он должен совпадать с `create_folder`; оставьте его пустым, если хотите, чтобы в контекстном меню не отображались значки.

<a id="entry-d9c821cd67c1f3"></a>

### `menu_open_bundle`

Категория темы `icon` · Тип `Texture2D`

Значок для пункта контекстного меню «Показать содержимое пакета». Этот пункт отображается только для пакетов macOS.

<a id="entry-6f4a6a738ce103"></a>

### `menu_refresh`

Категория темы `icon` · Тип `Texture2D`

Значок для пункта контекстного меню «Обновить». Обычно он должен совпадать с `reload`; оставьте его пустым, если хотите, чтобы в контекстном меню не отображались значки.

<a id="entry-4679df09d98702"></a>

### `menu_show_in_file_manager`

Категория темы `icon` · Тип `Texture2D`

Значок для пункта контекстного меню «Показать в файловом менеджере».

<a id="entry-66078d08cf18f7"></a>

### `parent_folder`

Категория темы `icon` · Тип `Texture2D`

Пользовательский значок для стрелки родительской папки.

<a id="entry-5e49530cb8ce2f"></a>

### `reload`

Категория темы `icon` · Тип `Texture2D`

Пользовательский значок для кнопки "Обновить".

<a id="entry-a75af5757383ac"></a>

### `sort`

Категория темы `icon` · Тип `Texture2D`

Пользовательский значок для меню параметров сортировки.

<a id="entry-c6f98c923dd261"></a>

### `thumbnail_mode`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки, включающей режим миниатюр.

<a id="entry-5446adf1cba4f9"></a>

### `toggle_filename_filter`

Категория темы `icon` · Тип `Texture2D`

Пользовательский значок для переключателя фильтра по именам файлов.

<a id="entry-20125b6e0b7b07"></a>

### `toggle_hidden`

Категория темы `icon` · Тип `Texture2D`

Пользовательский значок для кнопки переключения скрытой информации.

## Сигналы

<a id="entry-acdbf82eb0fa6c"></a>

### `dir_selected(dir: String)`

Выдается, когда пользователь выбирает каталог.

<a id="entry-ea85b5b1030d52"></a>

### `file_selected(path: String)`

Генерируется, когда пользователь выбирает файл двойным щелчком или нажимает кнопку **ОК**.

<a id="entry-d7905f1b447155"></a>

### `filename_filter_changed(filter: String)`

Выдается при изменении фильтра имен файлов.

<a id="entry-4494f0afa87b2a"></a>

### `files_selected(paths: PackedStringArray)`

Выдается, когда пользователь выбирает несколько файлов.

## Константы и перечисления

<a id="entry-d5501fc35bebce"></a>

### `FILE_MODE_OPEN_FILE`

Значение `0` · Перечисление `FileMode`

Диалоговое окно позволяет выбрать один и только один файл.

<a id="entry-df4c3cb9333023"></a>

### `FILE_MODE_OPEN_FILES`

Значение `1` · Перечисление `FileMode`

Диалоговое окно позволяет выбрать несколько файлов.

<a id="entry-ec4e0bd034f3ab"></a>

### `FILE_MODE_OPEN_DIR`

Значение `2` · Перечисление `FileMode`

В диалоговом окне можно выбрать только каталог, но не файл.

<a id="entry-243186b357979c"></a>

### `FILE_MODE_OPEN_ANY`

Значение `3` · Перечисление `FileMode`

Диалог позволяет выбрать один файл или каталог.

<a id="entry-ce5ee942249d07"></a>

### `FILE_MODE_SAVE_FILE`

Значение `4` · Перечисление `FileMode`

Диалоговое окно выдаст предупреждение, если файл уже существует.

<a id="entry-efc6067ee84d35"></a>

### `ACCESS_RESOURCES`

Значение `0` · Перечисление `Access`

Диалоговое окно позволяет получить доступ только к файлам, находящимся по пути [Resource](type-Resource.md) (`res://`).

<a id="entry-67f3acc57addf6"></a>

### `ACCESS_USERDATA`

Значение `1` · Перечисление `Access`

Диалоговое окно позволяет получить доступ только к файлам, находящимся по пути к данным пользователя (`user://`).

<a id="entry-aef58211582d83"></a>

### `ACCESS_FILESYSTEM`

Значение `2` · Перечисление `Access`

Диалоговое окно позволяет получить доступ к файлам во всей файловой системе.

<a id="entry-c3d1385e5dadb2"></a>

### `DISPLAY_THUMBNAILS`

Значение `0` · Перечисление `DisplayMode`

Диалог отображает файлы в виде сетки миниатюр. Используйте `thumbnail_size` для настройки их размера.

<a id="entry-9c3feae8deb892"></a>

### `DISPLAY_LIST`

Значение `1` · Перечисление `DisplayMode`

В диалоговом окне файлы отображаются в виде списка имен файлов.

<a id="entry-348e33698415fa"></a>

### `CUSTOMIZATION_HIDDEN_FILES`

Значение `0` · Перечисление `Customization`

Включает/выключает видимость кнопки «Избранное» и списка избранного в левой части диалогового окна.
Эквивалентно `hidden_files_toggle_enabled`.

<a id="entry-821d1ae2dcda37"></a>

### `CUSTOMIZATION_CREATE_FOLDER`

Значение `1` · Перечисление `Customization`

Если включено, отображает кнопку для создания новых каталогов (при использовании `FILE_MODE_OPEN_DIR`, `FILE_MODE_OPEN_ANY` или `FILE_MODE_SAVE_FILE`).
Эквивалентно `folder_creation_enabled`.

<a id="entry-02df904163ec73"></a>

### `CUSTOMIZATION_FILE_FILTER`

Значение `2` · Перечисление `Customization`

Если включено, отображается кнопка переключения фильтра файлов.
Эквивалентно `file_filter_toggle_enabled`.

<a id="entry-367c0bb0b65bc6"></a>

### `CUSTOMIZATION_FILE_SORT`

Значение `3` · Перечисление `Customization`

Если включено, отображает кнопку параметров сортировки файлов.
Эквивалентно `file_sort_options_enabled`.

<a id="entry-5c95448b88ab36"></a>

### `CUSTOMIZATION_FAVORITES`

Значение `4` · Перечисление `Customization`

Если включено, в левой части диалогового окна отображается кнопка переключения избранного и список избранного.
Эквивалентно `favorites_enabled`.

<a id="entry-67f3889032da6c"></a>

### `CUSTOMIZATION_RECENT`

Значение `5` · Перечисление `Customization`

Если включено, отображает список последних каталогов в левой части диалогового окна.
Эквивалентно `recent_list_enabled`.

<a id="entry-226c4804b82ea5"></a>

### `CUSTOMIZATION_LAYOUT`

Значение `6` · Перечисление `Customization`

Если включено, отображаются кнопки переключения макета (список/миниатюры).
Эквивалентно `layout_toggle_enabled`.

<a id="entry-a3e25930488b4d"></a>

### `CUSTOMIZATION_OVERWRITE_WARNING`

Значение `7` · Перечисление `Customization`

Если включено, [FileDialog](type-FileDialog.md) предупредит пользователя перед перезаписью файлов в режиме сохранения.
Эквивалентно `overwrite_warning_enabled`.

<a id="entry-76ecbe6fc1a879"></a>

### `CUSTOMIZATION_DELETE`

Значение `8` · Перечисление `Customization`

Если эта опция включена, в контекстном меню отобразится пункт «Удалить», позволяющий перемещать файлы и папки в корзину.
Эквивалентно `deleting_enabled`.

## Дополнительные методы в дампе Windows

<a id="entry-01babdfe00448b"></a>

### `set_filters(filters: PackedStringArray) → void`

[file_dialog.cpp, строка 1282](../source/scene/f6f1046a5f5c2c.html#f50)

Записывает значение свойства `filters`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-46ed96666d014c"></a>

### `get_filters() → PackedStringArray`

[file_dialog.cpp, строка 1301](../source/scene/f6f1046a5f5c2c.html#f52)

Возвращает значение свойства `filters`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1fd843620288a4"></a>

### `set_filename_filter(filter: String) → void`

[file_dialog.cpp, строка 1291](../source/scene/f6f1046a5f5c2c.html#f51)

Записывает значение свойства `filename_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-61aa3a7c2ff279"></a>

### `get_filename_filter() → String`

[file_dialog.cpp, строка 1305](../source/scene/f6f1046a5f5c2c.html#f53)

Возвращает значение свойства `filename_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5b052a34e7b635"></a>

### `set_option_count(count: int) → void`

[file_dialog.cpp, строка 2091](../source/scene/f6f1046a5f5c2c.html#f108)

Записывает значение свойства `option_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9fdfc33267c33e"></a>

### `get_option_count() → int`

[file_dialog.cpp, строка 2106](../source/scene/f6f1046a5f5c2c.html#f109)

Возвращает значение свойства `option_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b33b4f1b29da18"></a>

### `get_current_dir() → String`

[file_dialog.cpp, строка 1309](../source/scene/f6f1046a5f5c2c.html#f54)

Возвращает значение свойства `current_dir`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5b3c4cf41391cb"></a>

### `get_current_file() → String`

[file_dialog.cpp, строка 1313](../source/scene/f6f1046a5f5c2c.html#f55)

Возвращает значение свойства `current_file`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-926c2accf29a36"></a>

### `get_current_path() → String`

[file_dialog.cpp, строка 1317](../source/scene/f6f1046a5f5c2c.html#f56)

Возвращает значение свойства `current_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-677ec7bfb40085"></a>

### `set_current_dir(dir: String) → void`

[file_dialog.cpp, строка 1321](../source/scene/f6f1046a5f5c2c.html#f57)

Записывает значение свойства `current_dir`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5bacacdffc273b"></a>

### `set_current_file(file: String) → void`

[file_dialog.cpp, строка 1330](../source/scene/f6f1046a5f5c2c.html#f58)

Записывает значение свойства `current_file`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5c930e259ef017"></a>

### `set_current_path(path: String) → void`

[file_dialog.cpp, строка 1340](../source/scene/f6f1046a5f5c2c.html#f59)

Записывает значение свойства `current_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e530eb9c73a4c"></a>

### `set_mode_overrides_title(override: bool) → void`

[file_dialog.cpp, строка 1380](../source/scene/f6f1046a5f5c2c.html#f62)

Записывает значение свойства `mode_overrides_title`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-98440d01cfec64"></a>

### `is_mode_overriding_title() → bool`

[file_dialog.cpp, строка 1384](../source/scene/f6f1046a5f5c2c.html#f63)

Возвращает значение свойства `mode_overrides_title`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d1c33df6683f1a"></a>

### `set_file_mode(mode: enum::FileDialog.FileMode) → void`

[file_dialog.cpp, строка 1388](../source/scene/f6f1046a5f5c2c.html#f64)

Записывает значение свойства `file_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-615e31e9eaf5b6"></a>

### `get_file_mode() → enum::FileDialog.FileMode`

[file_dialog.cpp, строка 1438](../source/scene/f6f1046a5f5c2c.html#f65)

Возвращает значение свойства `file_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9f7dbc849a434f"></a>

### `set_display_mode(mode: enum::FileDialog.DisplayMode) → void`

[file_dialog.cpp, строка 1442](../source/scene/f6f1046a5f5c2c.html#f66)

Записывает значение свойства `display_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-be95a240df6cc9"></a>

### `get_display_mode() → enum::FileDialog.DisplayMode`

[file_dialog.cpp, строка 1459](../source/scene/f6f1046a5f5c2c.html#f67)

Возвращает значение свойства `display_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dd0af6846c2692"></a>

### `set_access(access: enum::FileDialog.Access) → void`

[file_dialog.cpp, строка 1535](../source/scene/f6f1046a5f5c2c.html#f74)

Записывает значение свойства `access`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9eac396a73b657"></a>

### `get_access() → enum::FileDialog.Access`

[file_dialog.cpp, строка 1605](../source/scene/f6f1046a5f5c2c.html#f79)

Возвращает значение свойства `access`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9bec26c825044d"></a>

### `set_root_subfolder(dir: String) → void`

[file_dialog.cpp, строка 1358](../source/scene/f6f1046a5f5c2c.html#f60)

Записывает значение свойства `root_subfolder`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6b584fe7d0eca7"></a>

### `get_root_subfolder() → String`

[file_dialog.cpp, строка 1376](../source/scene/f6f1046a5f5c2c.html#f61)

Возвращает значение свойства `root_subfolder`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1768df36cc1db2"></a>

### `set_show_hidden_files(show: bool) → void`

[file_dialog.cpp, строка 2273](../source/scene/f6f1046a5f5c2c.html#f111)

Записывает значение свойства `show_hidden_files`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bed9ef4419cd39"></a>

### `is_showing_hidden_files() → bool`

[file_dialog.cpp, строка 2301](../source/scene/f6f1046a5f5c2c.html#f114)

Возвращает значение свойства `show_hidden_files`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dbe6f25063d58c"></a>

### `set_use_native_dialog(native: bool) → void`

[file_dialog.cpp, строка 2321](../source/scene/f6f1046a5f5c2c.html#f119)

Записывает значение свойства `use_native_dialog`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-06a9429f742fd7"></a>

### `get_use_native_dialog() → bool`

[file_dialog.cpp, строка 2337](../source/scene/f6f1046a5f5c2c.html#f120)

Возвращает значение свойства `use_native_dialog`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/file_dialog.compat.inc](../source/scene/9ed47a6a763eca.html)
- [scene/gui/file_dialog.cpp](../source/scene/f6f1046a5f5c2c.html)
- [scene/gui/file_dialog.h](../source/scene/a698233517abfa.html)
