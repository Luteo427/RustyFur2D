# IP

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/IP.xml)

Интернет-протокол (IP) поддерживает такие функции, как разрешение DNS.

IP содержит функции поддержки для интернет-протокола (IP). Поддержка TCP/IP находится в разных классах (см. [StreamPeerTCP](type-StreamPeerTCP.md) и [TCPServer](type-TCPServer.md)). IP обеспечивает поддержку разрешения имен хостов DNS, как блокирующего, так и потокового.

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-144524a9602d3e"></a>

### `clear_cache(hostname: String = "") → void`

[ip.cpp, строка 245](../source/core/ebf27ef4af811e.html#f13)

Удаляет все кэшированные ссылки `hostname`. Если `hostname` не указан, удаляются все кэшированные IP-адреса.

<a id="entry-7f1bc8df8f9aca"></a>

### `erase_resolve_item(id: int) → void`

[ip.cpp, строка 239](../source/core/ebf27ef4af811e.html#f12)

Удаляет указанный элемент `id` из очереди. Это следует использовать для освобождения очереди после ее завершения, чтобы можно было выполнять больше запросов.

<a id="entry-8f99a64aebad62"></a>

### `get_local_addresses() → PackedStringArray`

[ip.cpp, строка 292](../source/core/ebf27ef4af811e.html#f16)

Модификаторы `const`

Возвращает все текущие адреса IPv4 и IPv6 пользователя в виде массива.

<a id="entry-bf0ec826c8771b"></a>

### `get_local_interfaces() → Dictionary[]`

Модификаторы `const`

Возвращает все сетевые адаптеры в виде массива.
Каждый адаптер представляет собой словарь в форме:


```
{
	"index": "1", # Индекс интерфейса.
	"name": "eth0", # Имя интерфейса.
	"friendly": "Ethernet One", # Понятное имя (может быть пустым).
	"addresses": ["192.168.1.101"], # Массив IP-адресов, связанных с этим интерфейсом.
}
```

<a id="entry-d4d93d8cb6b669"></a>

### `get_resolve_item_address(id: int) → String`

[ip.cpp, строка 199](../source/core/ebf27ef4af811e.html#f10)

Модификаторы `const`

Возвращает IP-адрес имени хоста в очереди, учитывая его очередь `id`. Возвращает пустую строку в случае ошибки или если разрешение еще не произошло (см. `get_resolve_item_status`).

<a id="entry-417064b43a4ff7"></a>

### `get_resolve_item_addresses(id: int) → Array`

[ip.cpp, строка 219](../source/core/ebf27ef4af811e.html#f11)

Модификаторы `const`

Возвращает решенные адреса или пустой массив, если произошла ошибка или разрешение еще не произошло (см. `get_resolve_item_status`).

<a id="entry-510bebfa73c911"></a>

### `get_resolve_item_status(id: int) → int`

[ip.cpp, строка 188](../source/core/ebf27ef4af811e.html#f9)

Модификаторы `const`

Перечисление результата `IP.ResolverStatus`

Возвращает статус имени хоста в очереди как константу `ResolverStatus` с учетом его очереди `id`.

<a id="entry-4044bcf74be9d3"></a>

### `resolve_hostname(host: String, ip_type: int = 3) → String`

[ip.cpp, строка 126](../source/core/ebf27ef4af811e.html#f6)

keywords `dns`

Аргумент `ip_type` · Перечисление `IP.Type`

Возвращает IPv4 или IPv6-адрес указанного имени хоста при разрешении (метод блокирующего типа). Тип возвращаемого адреса зависит от константы `Type`, заданной как `ip_type`.

<a id="entry-daac8380beefc8"></a>

### `resolve_hostname_addresses(host: String, ip_type: int = 3) → PackedStringArray`

[ip.cpp, строка 131](../source/core/ebf27ef4af811e.html#f7)

Аргумент `ip_type` · Перечисление `IP.Type`

Разрешает заданное имя хоста блокирующим способом. Адреса возвращаются как [Array](type-Array.md) адресов IPv4 или IPv6 в зависимости от `ip_type`.

<a id="entry-9e452073fdb0e7"></a>

### `resolve_hostname_queue_item(host: String, ip_type: int = 3) → int`

[ip.cpp, строка 159](../source/core/ebf27ef4af811e.html#f8)

Аргумент `ip_type` · Перечисление `IP.Type`

Создает элемент очереди для преобразования имени хоста в адрес IPv4 или IPv6 в зависимости от константы `Type`, заданной как `ip_type`. Возвращает идентификатор очереди в случае успеха или `RESOLVER_INVALID_ID` в случае ошибки.

## Константы и перечисления

<a id="entry-2a1dde801c1db4"></a>

### `RESOLVER_STATUS_NONE`

Значение `0` · Перечисление `ResolverStatus`

Статус преобразователя имен хостов DNS: Нет статуса.

<a id="entry-632bf1830e5bd0"></a>

### `RESOLVER_STATUS_WAITING`

Значение `1` · Перечисление `ResolverStatus`

Состояние преобразователя имен хостов DNS: Ожидание.

<a id="entry-1e7f1362cb9335"></a>

### `RESOLVER_STATUS_DONE`

Значение `2` · Перечисление `ResolverStatus`

Статус преобразователя имен хостов DNS: Готово.

<a id="entry-c2cb9c77a5cbd1"></a>

### `RESOLVER_STATUS_ERROR`

Значение `3` · Перечисление `ResolverStatus`

Состояние преобразователя имен хостов DNS: Ошибка.

<a id="entry-f511d3c5ebf241"></a>

### `RESOLVER_MAX_QUERIES`

Значение `256`

Максимально допустимое количество одновременных запросов DNS-резолвера, при превышении возвращается `RESOLVER_INVALID_ID`.

<a id="entry-4e25bc09947cbb"></a>

### `RESOLVER_INVALID_ID`

Значение `-1`

Недопустимая константа ID. Возвращается, если превышена `RESOLVER_MAX_QUERIES`.

<a id="entry-336e5b7ebe3e08"></a>

### `TYPE_NONE`

Значение `0` · Перечисление `Type`

Тип адреса: Нет.

<a id="entry-f23e2993afda89"></a>

### `TYPE_IPV4`

Значение `1` · Перечисление `Type`

Тип адреса: Интернет-протокол версии 4 (IPv4).

<a id="entry-21151be3ef0618"></a>

### `TYPE_IPV6`

Значение `2` · Перечисление `Type`

Тип адреса: Интернет-протокол версии 6 (IPv6).

<a id="entry-25e7b3bbc48b7e"></a>

### `TYPE_ANY`

Значение `3` · Перечисление `Type`

Тип адреса: Любой.

## Реализация в исходниках

- [core/io/ip.cpp](../source/core/ebf27ef4af811e.html)
