# ConfigFile

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ConfigFile.xml)

Вспомогательный класс для обработки файлов в стиле INI.

Этот вспомогательный класс может использоваться для хранения значений [Variant](type-Variant.md) в файловой системе с использованием форматирования в стиле INI. Сохраненные значения идентифицируются разделом и ключом:


```
[section]
some_key=42
string_example="Hello World3D!"
a_vector=Vector3(1, 0, 2)
```


Сохраненные данные можно сохранить в файл или проанализировать из него, хотя объекты ConfigFile также можно использовать напрямую, без доступа к файловой системе.
В следующем примере показано, как создать простой [ConfigFile](type-ConfigFile.md) и сохранить его на диске:



```gdscript
# Создайте новый объект ConfigFile.
var config = ConfigFile.new()

# Сохраните некоторые значения.
config.set_value("Player1", "player_name", "Steve")
config.set_value("Player1", "best_score", 10)
config.set_value("Player2", "player_name", "V3geta")
config.set_value("Player2", "best_score", 9001)

# Сохраните его в файле (перезапишите, если он уже существует).
config.save("user://scores.cfg")
```




```csharp
// Создайте новый объект ConfigFile.
var config = new ConfigFile();

// Сохраните некоторые значения.
config.SetValue("Player1", "player_name", "Steve");
config.SetValue("Player1", "best_score", 10);
config.SetValue("Player2", "player_name", "V3geta");
config.SetValue("Player2", "best_score", 9001);

// Сохраните его в файле (перезапишите, если он уже существует).
config.Save("user://scores.cfg");
```



В этом примере показано, как можно загрузить указанный выше файл:



```gdscript
var score_data = {}
var config = ConfigFile.new()

# Загрузить данные из файла.
var err = config.load("user://scores.cfg")

# Если файл не загрузился, игнорируйте его.
if err != OK:
	return

# Повторите все разделы.
for player in config.get_sections():
	# Получите данные для каждого раздела.
	var player_name = config.get_value(player, "player_name")
	var player_score = config.get_value(player, "best_score")
	score_data[player_name] = player_score
```




```csharp
var score_data = new Godot.Collections.Dictionary();
var config = new ConfigFile();

// Загрузить данные из файла.
Error err = config.Load("user://scores.cfg");

// Если файл не загрузился, игнорируйте его.
if (err != Error.Ok)
{
	return;
}

// Повторите все разделы.
foreach (String player in config.GetSections())
{
	// Получите данные для каждого раздела.
	var player_name = (String)config.GetValue(player, "player_name");
	var player_score = (int)config.GetValue(player, "best_score");
	score_data[player_name] = player_score;
}
```



Любая операция, которая изменяет ConfigFile, например `set_value`, `clear` или `erasure_section`, изменяет только то, что загружено в память. Если вы хотите записать изменение в файл, вам нужно сохранить изменения с помощью `save`, `save_encrypted` или `save_encrypted_pass`.
Помните, что имена разделов и свойств не могут содержать пробелы. Все, что находится после пробела, будет проигнорировано при сохранении и загрузке.
Файлы конфигурации также могут содержать вручную написанные строки комментариев, начинающиеся с точки с запятой (`;`). Эти строки будут проигнорированы при разборе файла. Обратите внимание, что комментарии будут потеряны при сохранении файла конфигурации. Это может быть полезно для выделенных файлов конфигурации сервера, которые обычно никогда не перезаписываются без явного действия пользователя.
**Примечание:** Расширение файла, присвоенное ConfigFile, не влияет на его форматирование или поведение. По соглашению здесь используется расширение `.cfg`, но любое другое расширение, например `.ini`, также допустимо. Поскольку ни `.cfg`, ни `.ini` не стандартизированы, форматирование ConfigFile Godot может отличаться от файлов, написанных другими программами.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[config_file.cpp, строка 307](../source/core/9a9d1fd97902dc.html#f19)

Удаляет все содержимое конфигурации.

<a id="entry-28eccbc72c8f85"></a>

### `encode_to_text() → String`

[config_file.cpp, строка 123](../source/core/9a9d1fd97902dc.html#f8)

Модификаторы `const`

Получите текстовую версию этого файла конфигурации (тот же текст, который будет записан в файл).

<a id="entry-1b7de2a7149300"></a>

### `erase_section(section: String) → void`

[config_file.cpp, строка 108](../source/core/9a9d1fd97902dc.html#f6)

Удаляет указанный раздел вместе со всеми парами ключ-значение внутри. Выдает ошибку, если раздел не существует.

<a id="entry-e367f40d3b384d"></a>

### `erase_section_key(section: String, key: String) → void`

[config_file.cpp, строка 113](../source/core/9a9d1fd97902dc.html#f7)

Удаляет указанный ключ в разделе. Выдает ошибку, если раздел или ключ не существуют.

<a id="entry-f547b8f7e2057b"></a>

### `get_section_keys(section: String) → PackedStringArray`

[config_file.cpp, строка 92](../source/core/9a9d1fd97902dc.html#f5)

Модификаторы `const`

Возвращает массив всех определенных идентификаторов ключей в указанном разделе. Вызывает ошибку и возвращает пустой массив, если раздел не существует.

<a id="entry-65f704b21aec8d"></a>

### `get_sections() → PackedStringArray`

[config_file.cpp, строка 79](../source/core/9a9d1fd97902dc.html#f4)

Модификаторы `const`

Возвращает массив всех определенных идентификаторов разделов.

<a id="entry-368333c439ca86"></a>

### `get_value(section: String, key: String, default: Variant = null) → Variant`

[config_file.cpp, строка 58](../source/core/9a9d1fd97902dc.html#f1)

Модификаторы `const`

Возвращает текущее значение для указанного раздела и ключа. Если раздел или ключ не существуют, метод возвращает резервное значение `default`. Если `default` не указан или установлен в `null`, также возникает ошибка.

<a id="entry-94d01a795de7cf"></a>

### `has_section(section: String) → bool`

[config_file.cpp, строка 68](../source/core/9a9d1fd97902dc.html#f2)

Модификаторы `const`

Возвращает `true`, если указанный раздел существует.

<a id="entry-3ec1cb89ee6168"></a>

### `has_section_key(section: String, key: String) → bool`

[config_file.cpp, строка 72](../source/core/9a9d1fd97902dc.html#f3)

Модификаторы `const`

Возвращает `true`, если указанная пара раздел-ключ существует.

<a id="entry-66c9e7d70dcb2c"></a>

### `load(path: String) → int`

[config_file.cpp, строка 213](../source/core/9a9d1fd97902dc.html#f13)

Перечисление результата `Error`

Загружает файл конфигурации, указанный в качестве параметра. Содержимое файла анализируется и загружается в объект [ConfigFile](type-ConfigFile.md), для которого был вызван метод. 
Возвращает `OK` в случае успеха или одно из других значений `Error`, если операция завершилась неудачей.

<a id="entry-8614335d59e3bb"></a>

### `load_encrypted(path: String, key: PackedByteArray) → int`

[config_file.cpp, строка 224](../source/core/9a9d1fd97902dc.html#f14)

Перечисление результата `Error`

Загружает зашифрованный файл конфигурации, указанный в качестве параметра, используя предоставленный `key` для его расшифровки. Содержимое файла анализируется и загружается в объект [ConfigFile](type-ConfigFile.md), для которого был вызван метод. 
Возвращает `OK` в случае успеха или одно из других значений `Error`, если операция не удалась.

<a id="entry-985150118565ca"></a>

### `load_encrypted_pass(path: String, password: String) → int`

[config_file.cpp, строка 241](../source/core/9a9d1fd97902dc.html#f15)

Перечисление результата `Error`

Загружает зашифрованный файл конфигурации, указанный в качестве параметра, используя предоставленный `password` для его расшифровки. Содержимое файла анализируется и загружается в объект [ConfigFile](type-ConfigFile.md), для которого был вызван метод. 
Возвращает `OK` в случае успеха или одно из других значений `Error`, если операция не удалась.

<a id="entry-10e659f7c74990"></a>

### `parse(data: String) → int`

[config_file.cpp, строка 268](../source/core/9a9d1fd97902dc.html#f17)

Перечисление результата `Error`

Анализирует переданную строку как содержимое файла конфигурации. Строка анализируется и загружается в объект ConfigFile, для которого был вызван метод. 
Возвращает `OK` в случае успеха или одно из других значений `Error`, если операция не удалась.

<a id="entry-a8312d2c8599ba"></a>

### `save(path: String) → int`

[config_file.cpp, строка 145](../source/core/9a9d1fd97902dc.html#f9)

Перечисление результата `Error`

Сохраняет содержимое объекта [ConfigFile](type-ConfigFile.md) в файл, указанный в качестве параметра. Выходной файл использует структуру в стиле INI.
Возвращает `OK` в случае успеха или одно из других значений `Error`, если операция не удалась.

<a id="entry-3839f5641fa491"></a>

### `save_encrypted(path: String, key: PackedByteArray) → int`

[config_file.cpp, строка 156](../source/core/9a9d1fd97902dc.html#f10)

Перечисление результата `Error`

Сохраняет содержимое объекта [ConfigFile](type-ConfigFile.md) в зашифрованном файле AES-256, указанном в качестве параметра, используя предоставленный `key` для его шифрования. Выходной файл использует структуру в стиле INI.
Возвращает `OK` в случае успеха или одно из других значений `Error`, если операция не удалась.

<a id="entry-ceaa8fc7b11c71"></a>

### `save_encrypted_pass(path: String, password: String) → int`

[config_file.cpp, строка 173](../source/core/9a9d1fd97902dc.html#f11)

Перечисление результата `Error`

Сохраняет содержимое объекта [ConfigFile](type-ConfigFile.md) в зашифрованном файле AES-256, указанном в качестве параметра, используя предоставленный `password` для его шифрования. Выходной файл использует структуру в стиле INI.
Возвращает `OK` в случае успеха или одно из других значений `Error`, если операция не удалась.

<a id="entry-9c0dccc8f4eebe"></a>

### `set_value(section: String, key: String, value: Variant) → void`

[config_file.cpp, строка 38](../source/core/9a9d1fd97902dc.html#f0)

Присваивает значение указанному ключу указанного раздела. Если раздел или ключ не существуют, они создаются. Передача значения `null` удаляет указанный ключ, если он существует, и удаляет раздел, если он оказывается пустым после удаления ключа.

## Реализация в исходниках

- [core/io/config_file.cpp](../source/core/9a9d1fd97902dc.html)
