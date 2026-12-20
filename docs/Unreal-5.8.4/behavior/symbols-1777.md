# Записи 1776001–1777000

[По модулям](README.md) · [Предыдущий том](symbols-1776.md) · [Следующий том](symbols-1778.md)

<a id="sym-1776001"></a>

## CefStructBase::DetachTo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 89 · function

```
void CefStructBase::DetachTo(struct_type & target)
```

AST · строки 89–101

```
90 Если (attached_to_ != &target)
93   Вызывает Clear(&target)
97 Вызывает memcpy(&target, static_cast<struct_type*>(this), sizeof(struct_type))
100 Вызывает Init()
```

<a id="sym-1776002"></a>

## CefStructBase::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 107 · function

```
void CefStructBase::Set(const struct_type & source,bool copy)
```

Передаёт управление traits::set с аргументами &source, this, copy. Сам вызов записан как отдельная инструкция.

AST · строки 107–109

```
108 Вызывает traits::set(&source, this, copy)
```

<a id="sym-1776003"></a>

## CefStructBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 111 · function

```
CefStructBase & CefStructBase::operator =(const CefStructBase & s)
```

Границы Ctags · строки 111–113

```
112 Возвращает operator=(static_cast<const struct_type&>(s))
```

<a id="sym-1776004"></a>

## CefStructBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 115 · function

```
CefStructBase & CefStructBase::operator =(const struct_type & s)
```

Границы Ctags · строки 115–118

```
116 Вызывает Set(s, true)
117 Возвращает *this
```

<a id="sym-1776005"></a>

## CefStructBase::Init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 121 · function

```
void CefStructBase::Init()
```

AST · строки 121–125

```
122 Вызывает memset(static_cast<struct_type*>(this), 0, sizeof(struct_type))
123 Записывает в attached_to_ значение NULL
124 Вызывает traits::init(this)
```

<a id="sym-1776006"></a>

## CefStructBase::Clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 127 · function

```
void CefStructBase::Clear(struct_type * s)
```

Передаёт управление traits::clear с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 127–127

```
127 Вызывает traits::clear(s)
```

<a id="sym-1776007"></a>

## CefPoint::CefPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 137 · function

```
CefPoint::CefPoint()
```

AST · строки 137–137

```
137 Инициализирует — : cef_point_t{}
137 Пустое тело функции.
```

<a id="sym-1776008"></a>

## CefPoint::CefPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 138 · function

```
CefPoint::CefPoint(const cef_point_t & r)
```

AST · строки 138–138

```
138 Инициализирует — : cef_point_t(r)
138 Пустое тело функции.
```

<a id="sym-1776009"></a>

## CefPoint::CefPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 139 · function

```
CefPoint::CefPoint(int x,int y)
```

AST · строки 139–139

```
139 Инициализирует — : cef_point_t{x, y}
139 Пустое тело функции.
```

<a id="sym-1776010"></a>

## CefPoint::IsEmpty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 141 · function

```
bool CefPoint::IsEmpty() const
```

AST · строки 141–141

```
141 Возвращает x <= 0 && y <= 0
```

<a id="sym-1776011"></a>

## CefPoint::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 142 · function

```
void CefPoint::Set(int x_val,int y_val)
```

AST · строки 142–142

```
142 Операция — x = x_val, y = y_val
```

<a id="sym-1776012"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 145 · function

```
bool operator ==(const CefPoint & a,const CefPoint & b)
```

AST · строки 145–147

```
146 Возвращает a.x == b.x && a.y == b.y
```

<a id="sym-1776013"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 149 · function

```
bool operator !=(const CefPoint & a,const CefPoint & b)
```

AST · строки 149–151

```
150 Возвращает !(a == b)
```

<a id="sym-1776014"></a>

## CefRect::CefRect

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 158 · function

```
CefRect::CefRect()
```

AST · строки 158–158

```
158 Инициализирует — : cef_rect_t{}
158 Пустое тело функции.
```

<a id="sym-1776015"></a>

## CefRect::CefRect

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 159 · function

```
CefRect::CefRect(const cef_rect_t & r)
```

AST · строки 159–159

```
159 Инициализирует — : cef_rect_t(r)
159 Пустое тело функции.
```

<a id="sym-1776016"></a>

## CefRect::CefRect

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 160 · function

```
CefRect::CefRect(int x,int y,int width,int height)
```

AST · строки 160–161

```
161 Инициализирует — : cef_rect_t{x, y, width, height}
161 Пустое тело функции.
```

<a id="sym-1776017"></a>

## CefRect::IsEmpty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 163 · function

```
bool CefRect::IsEmpty() const
```

AST · строки 163–163

```
163 Возвращает width <= 0 || height <= 0
```

<a id="sym-1776018"></a>

## CefRect::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 164 · function

```
void CefRect::Set(int x_val,int y_val,int width_val,int height_val)
```

AST · строки 164–166

```
165 Операция — x = x_val, y = y_val, width = width_val, height = height_val
```

<a id="sym-1776019"></a>

## CefRect::Contains

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 173 · function

```
bool CefRect::Contains(int point_x,int point_y) const
```

AST · строки 173–176

```
174 Возвращает (point_x >= x) && (point_x < x + width) && (point_y >= y) && (point_y < y + height)
```

<a id="sym-1776020"></a>

## CefRect::Contains

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 177 · function

```
bool CefRect::Contains(const CefPoint & point) const
```

Возвращает результат Contains с аргументами point.x, point.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–179

```
178 Возвращает Contains(point.x, point.y)
```

<a id="sym-1776021"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 182 · function

```
bool operator ==(const CefRect & a,const CefRect & b)
```

AST · строки 182–184

```
183 Возвращает a.x == b.x && a.y == b.y && a.width == b.width && a.height == b.height
```

<a id="sym-1776022"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 186 · function

```
bool operator !=(const CefRect & a,const CefRect & b)
```

AST · строки 186–188

```
187 Возвращает !(a == b)
```

<a id="sym-1776023"></a>

## CefSize::CefSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 195 · function

```
CefSize::CefSize()
```

AST · строки 195–195

```
195 Инициализирует — : cef_size_t{}
195 Пустое тело функции.
```

<a id="sym-1776024"></a>

## CefSize::CefSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 196 · function

```
CefSize::CefSize(const cef_size_t & r)
```

AST · строки 196–196

```
196 Инициализирует — : cef_size_t(r)
196 Пустое тело функции.
```

<a id="sym-1776025"></a>

## CefSize::CefSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 197 · function

```
CefSize::CefSize(int width,int height)
```

AST · строки 197–197

```
197 Инициализирует — : cef_size_t{width, height}
197 Пустое тело функции.
```

<a id="sym-1776026"></a>

## CefSize::IsEmpty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 199 · function

```
bool CefSize::IsEmpty() const
```

AST · строки 199–199

```
199 Возвращает width <= 0 || height <= 0
```

<a id="sym-1776027"></a>

## CefSize::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 200 · function

```
void CefSize::Set(int width_val,int height_val)
```

AST · строки 200–202

```
201 Операция — width = width_val, height = height_val
```

<a id="sym-1776028"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 205 · function

```
bool operator ==(const CefSize & a,const CefSize & b)
```

AST · строки 205–207

```
206 Возвращает a.width == b.width && a.height == b.height
```

<a id="sym-1776029"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 209 · function

```
bool operator !=(const CefSize & a,const CefSize & b)
```

AST · строки 209–211

```
210 Возвращает !(a == b)
```

<a id="sym-1776030"></a>

## CefRange::CefRange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 218 · function

```
CefRange::CefRange()
```

AST · строки 218–218

```
218 Инициализирует — : cef_range_t{}
218 Пустое тело функции.
```

<a id="sym-1776031"></a>

## CefRange::CefRange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 219 · function

```
CefRange::CefRange(const cef_range_t & r)
```

AST · строки 219–219

```
219 Инициализирует — : cef_range_t(r)
219 Пустое тело функции.
```

<a id="sym-1776032"></a>

## CefRange::CefRange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 220 · function

```
CefRange::CefRange(uint32_t from,uint32_t to)
```

AST · строки 220–220

```
220 Инициализирует — : cef_range_t{from, to}
220 Пустое тело функции.
```

<a id="sym-1776033"></a>

## CefRange::InvalidRange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 222 · function

```
CefRange CefRange::InvalidRange()
```

AST · строки 222–225

```
223 Возвращает CefRange((std::numeric_limits<uint32_t>::max)(), (std::numeric_limits<uint32_t>::max)())
```

<a id="sym-1776034"></a>

## CefRange::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 227 · function

```
void CefRange::Set(int from_val,int to_val)
```

AST · строки 227–227

```
227 Операция — from = from_val, to = to_val
```

<a id="sym-1776035"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 230 · function

```
bool operator ==(const CefRange & a,const CefRange & b)
```

AST · строки 230–232

```
231 Возвращает a.from == b.from && a.to == b.to
```

<a id="sym-1776036"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 234 · function

```
bool operator !=(const CefRange & a,const CefRange & b)
```

AST · строки 234–236

```
235 Возвращает !(a == b)
```

<a id="sym-1776037"></a>

## CefInsets::CefInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 243 · function

```
CefInsets::CefInsets()
```

AST · строки 243–243

```
243 Инициализирует — : cef_insets_t{}
243 Пустое тело функции.
```

<a id="sym-1776038"></a>

## CefInsets::CefInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 244 · function

```
CefInsets::CefInsets(const cef_insets_t & r)
```

AST · строки 244–244

```
244 Инициализирует — : cef_insets_t(r)
244 Пустое тело функции.
```

<a id="sym-1776039"></a>

## CefInsets::CefInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 245 · function

```
CefInsets::CefInsets(int top,int left,int bottom,int right)
```

AST · строки 245–246

```
246 Инициализирует — : cef_insets_t{top, left, bottom, right}
246 Пустое тело функции.
```

<a id="sym-1776040"></a>

## CefInsets::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 248 · function

```
void CefInsets::Set(int top_val,int left_val,int bottom_val,int right_val)
```

AST · строки 248–250

```
249 Операция — top = top_val, left = left_val, bottom = bottom_val, right = right_val
```

<a id="sym-1776041"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 253 · function

```
bool operator ==(const CefInsets & a,const CefInsets & b)
```

AST · строки 253–256

```
254 Возвращает a.top == b.top && a.left == b.left && a.bottom == b.bottom && a.right == b.right
```

<a id="sym-1776042"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 258 · function

```
bool operator !=(const CefInsets & a,const CefInsets & b)
```

AST · строки 258–260

```
259 Возвращает !(a == b)
```

<a id="sym-1776043"></a>

## CefDraggableRegion::CefDraggableRegion

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 267 · function

```
CefDraggableRegion::CefDraggableRegion()
```

AST · строки 267–267

```
267 Инициализирует — : cef_draggable_region_t{}
267 Пустое тело функции.
```

<a id="sym-1776044"></a>

## CefDraggableRegion::CefDraggableRegion

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 268 · function

```
CefDraggableRegion::CefDraggableRegion(const cef_draggable_region_t & r)
```

AST · строки 268–269

```
269 Инициализирует — : cef_draggable_region_t(r)
269 Пустое тело функции.
```

<a id="sym-1776045"></a>

## CefDraggableRegion::CefDraggableRegion

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 270 · function

```
CefDraggableRegion::CefDraggableRegion(const cef_rect_t & bounds,bool draggable)
```

AST · строки 270–271

```
271 Инициализирует — : cef_draggable_region_t{bounds, draggable}
271 Пустое тело функции.
```

<a id="sym-1776046"></a>

## CefDraggableRegion::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 273 · function

```
void CefDraggableRegion::Set(const CefRect & bounds_val,bool draggable_val)
```

AST · строки 273–275

```
274 Операция — bounds = bounds_val, draggable = draggable_val
```

<a id="sym-1776047"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 278 · function

```
bool operator ==(const CefDraggableRegion & a,const CefDraggableRegion & b)
```

AST · строки 278–281

```
280 Возвращает a.bounds == b.bounds && a.draggable == b.draggable
```

<a id="sym-1776048"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 283 · function

```
bool operator !=(const CefDraggableRegion & a,const CefDraggableRegion & b)
```

AST · строки 283–286

```
285 Возвращает !(a == b)
```

<a id="sym-1776049"></a>

## CefScreenInfo::CefScreenInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 294 · function

```
CefScreenInfo::CefScreenInfo()
```

AST · строки 294–294

```
294 Инициализирует — : cef_screen_info_t{}
294 Пустое тело функции.
```

<a id="sym-1776050"></a>

## CefScreenInfo::CefScreenInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 295 · function

```
CefScreenInfo::CefScreenInfo(const cef_screen_info_t & r)
```

AST · строки 295–295

```
295 Инициализирует — : cef_screen_info_t(r)
295 Пустое тело функции.
```

<a id="sym-1776051"></a>

## CefScreenInfo::CefScreenInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 296 · function

```
CefScreenInfo::CefScreenInfo(float device_scale_factor,int depth,int depth_per_component,bool is_monochrome,const cef_rect_t & rect,const cef_rect_t & available_rect)
```

AST · строки 296–303

```
302 Инициализирует — : cef_screen_info_t{device_scale_factor, depth, depth_per_component, is_monochrome, rect, available_rect}
303 Пустое тело функции.
```

<a id="sym-1776052"></a>

## CefScreenInfo::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 305 · function

```
void CefScreenInfo::Set(float device_scale_factor_val,int depth_val,int depth_per_component_val,bool is_monochrome_val,const CefRect & rect_val,const CefRect & available_rect_val)
```

AST · строки 305–317

```
311 Записывает в device_scale_factor значение device_scale_factor_val
312 Записывает в depth значение depth_val
313 Записывает в depth_per_component значение depth_per_component_val
314 Записывает в is_monochrome значение is_monochrome_val
315 Записывает в rect значение rect_val
316 Записывает в available_rect значение available_rect_val
```

<a id="sym-1776053"></a>

## CefKeyEvent::CefKeyEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 325 · function

```
CefKeyEvent::CefKeyEvent()
```

AST · строки 325–325

```
325 Инициализирует — : cef_key_event_t{}
325 Пустое тело функции.
```

<a id="sym-1776054"></a>

## CefKeyEvent::CefKeyEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 326 · function

```
CefKeyEvent::CefKeyEvent(const cef_key_event_t & r)
```

AST · строки 326–326

```
326 Инициализирует — : cef_key_event_t(r)
326 Пустое тело функции.
```

<a id="sym-1776055"></a>

## CefMouseEvent::CefMouseEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 334 · function

```
CefMouseEvent::CefMouseEvent()
```

AST · строки 334–334

```
334 Инициализирует — : cef_mouse_event_t{}
334 Пустое тело функции.
```

<a id="sym-1776056"></a>

## CefMouseEvent::CefMouseEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 335 · function

```
CefMouseEvent::CefMouseEvent(const cef_mouse_event_t & r)
```

AST · строки 335–335

```
335 Инициализирует — : cef_mouse_event_t(r)
335 Пустое тело функции.
```

<a id="sym-1776057"></a>

## CefTouchEvent::CefTouchEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 343 · function

```
CefTouchEvent::CefTouchEvent()
```

AST · строки 343–343

```
343 Инициализирует — : cef_touch_event_t{}
343 Пустое тело функции.
```

<a id="sym-1776058"></a>

## CefTouchEvent::CefTouchEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 344 · function

```
CefTouchEvent::CefTouchEvent(const cef_touch_event_t & r)
```

AST · строки 344–344

```
344 Инициализирует — : cef_touch_event_t(r)
344 Пустое тело функции.
```

<a id="sym-1776059"></a>

## CefPopupFeatures::CefPopupFeatures

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 352 · function

```
CefPopupFeatures::CefPopupFeatures()
```

AST · строки 352–352

```
352 Инициализирует — : cef_popup_features_t{}
352 Пустое тело функции.
```

<a id="sym-1776060"></a>

## CefPopupFeatures::CefPopupFeatures

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 353 · function

```
CefPopupFeatures::CefPopupFeatures(const cef_popup_features_t & r)
```

AST · строки 353–353

```
353 Инициализирует — : cef_popup_features_t(r)
353 Пустое тело функции.
```

<a id="sym-1776061"></a>

## CefSettingsTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 359 · function

```
void CefSettingsTraits::init(struct_type * s)
```

AST · строки 359–359

```
359 Записывает в s->size значение sizeof(struct_type)
```

<a id="sym-1776062"></a>

## CefSettingsTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 361 · function

```
void CefSettingsTraits::clear(struct_type * s)
```

AST · строки 361–377

```
362 Вызывает cef_string_clear(&s->browser_subprocess_path)
363 Вызывает cef_string_clear(&s->framework_dir_path)
364 Вызывает cef_string_clear(&s->main_bundle_path)
365 Вызывает cef_string_clear(&s->cache_path)
366 Вызывает cef_string_clear(&s->root_cache_path)
367 Вызывает cef_string_clear(&s->user_agent)
368 Вызывает cef_string_clear(&s->user_agent_product)
369 Вызывает cef_string_clear(&s->locale)
370 Вызывает cef_string_clear(&s->log_file)
371 Вызывает cef_string_clear(&s->javascript_flags)
372 Вызывает cef_string_clear(&s->resources_dir_path)
373 Вызывает cef_string_clear(&s->locales_dir_path)
374 Вызывает cef_string_clear(&s->accept_language_list)
375 Вызывает cef_string_clear(&s->cookieable_schemes_list)
376 Вызывает cef_string_clear(&s->chrome_policy_id)
```

<a id="sym-1776063"></a>

## CefSettingsTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 379 · function

```
void CefSettingsTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 379–439

```
382 Записывает в target->no_sandbox значение src->no_sandbox
383 Вызывает cef_string_set(src->browser_subprocess_path.str, src->browser_subprocess_path.length, &target->browser_subprocess_path, copy)
386 Вызывает cef_string_set(src->framework_dir_path.str, src->framework_dir_path.length, &target->framework_dir_path, copy)
388 Вызывает cef_string_set(src->main_bundle_path.str, src->main_bundle_path.length, &target->main_bundle_path, copy)
390 Записывает в target->multi_threaded_message_loop значение src->multi_threaded_message_loop
391 Записывает в target->external_message_pump значение src->external_message_pump
392 Записывает в target->windowless_rendering_enabled значение src->windowless_rendering_enabled
393 Записывает в target->command_line_args_disabled значение src->command_line_args_disabled
395 Вызывает cef_string_set(src->cache_path.str, src->cache_path.length, &target->cache_path, copy)
397 Вызывает cef_string_set(src->root_cache_path.str, src->root_cache_path.length, &target->root_cache_path, copy)
399 Записывает в target->persist_session_cookies значение src->persist_session_cookies
401 Вызывает cef_string_set(src->user_agent.str, src->user_agent.length, &target->user_agent, copy)
403 Вызывает cef_string_set(src->user_agent_product.str, src->user_agent_product.length, &target->user_agent_product, copy)
405 Вызывает cef_string_set(src->locale.str, src->locale.length, &target->locale, copy)
407 Вызывает cef_string_set(src->log_file.str, src->log_file.length, &target->log_file, copy)
409 Записывает в target->log_severity значение src->log_severity
410 Записывает в target->log_items значение src->log_items
411 Вызывает cef_string_set(src->javascript_flags.str, src->javascript_flags.length, &target->javascript_flags, copy)
414 Вызывает cef_string_set(src->resources_dir_path.str, src->resources_dir_path.length, &target->resources_dir_path, copy)
416 Вызывает cef_string_set(src->locales_dir_path.str, src->locales_dir_path.length, &target->locales_dir_path, copy)
418 Записывает в target->remote_debugging_port значение src->remote_debugging_port
419 Записывает в target->uncaught_exception_stack_size значение src->uncaught_exception_stack_size
420 Записывает в target->background_color значение src->background_color
422 Вызывает cef_string_set(src->accept_language_list.str, src->accept_language_list.length, &target->accept_language_list, copy)
426 Вызывает cef_string_set(src->cookieable_schemes_list.str, src->cookieable_schemes_list.length, &target->cookieable_schemes_list, copy)
429 Записывает в target->cookieable_schemes_exclude_defaults значение src->cookieable_schemes_exclude_defaults
432 Вызывает cef_string_set(src->chrome_policy_id.str, src->chrome_policy_id.length, &target->chrome_policy_id, copy)
434 Записывает в target->chrome_app_icon_id значение src->chrome_app_icon_id
436 Ветка препроцессора — #if defined(OS_POSIX) && !defined(OS_ANDROID)
437   Записывает в target->disable_signal_handlers значение src->disable_signal_handlers
```

<a id="sym-1776064"></a>

## CefRequestContextSettingsTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 450 · function

```
void CefRequestContextSettingsTraits::init(struct_type * s)
```

AST · строки 450–450

```
450 Записывает в s->size значение sizeof(struct_type)
```

<a id="sym-1776065"></a>

## CefRequestContextSettingsTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 452 · function

```
void CefRequestContextSettingsTraits::clear(struct_type * s)
```

AST · строки 452–456

```
453 Вызывает cef_string_clear(&s->cache_path)
454 Вызывает cef_string_clear(&s->accept_language_list)
455 Вызывает cef_string_clear(&s->cookieable_schemes_list)
```

<a id="sym-1776066"></a>

## CefRequestContextSettingsTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 458 · function

```
void CefRequestContextSettingsTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 458–473

```
461 Вызывает cef_string_set(src->cache_path.str, src->cache_path.length, &target->cache_path, copy)
463 Записывает в target->persist_session_cookies значение src->persist_session_cookies
464 Вызывает cef_string_set(src->accept_language_list.str, src->accept_language_list.length, &target->accept_language_list, copy)
468 Вызывает cef_string_set(src->cookieable_schemes_list.str, src->cookieable_schemes_list.length, &target->cookieable_schemes_list, copy)
471 Записывает в target->cookieable_schemes_exclude_defaults значение src->cookieable_schemes_exclude_defaults
```

<a id="sym-1776067"></a>

## CefBrowserSettingsTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 485 · function

```
void CefBrowserSettingsTraits::init(struct_type * s)
```

AST · строки 485–485

```
485 Записывает в s->size значение sizeof(struct_type)
```

<a id="sym-1776068"></a>

## CefBrowserSettingsTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 487 · function

```
void CefBrowserSettingsTraits::clear(struct_type * s)
```

AST · строки 487–496

```
488 Вызывает cef_string_clear(&s->standard_font_family)
489 Вызывает cef_string_clear(&s->fixed_font_family)
490 Вызывает cef_string_clear(&s->serif_font_family)
491 Вызывает cef_string_clear(&s->sans_serif_font_family)
492 Вызывает cef_string_clear(&s->cursive_font_family)
493 Вызывает cef_string_clear(&s->fantasy_font_family)
494 Вызывает cef_string_clear(&s->default_encoding)
495 Вызывает cef_string_clear(&s->user_agent_product)
```

<a id="sym-1776069"></a>

## CefBrowserSettingsTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 498 · function

```
void CefBrowserSettingsTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 498–549

```
501 Записывает в target->windowless_frame_rate значение src->windowless_frame_rate
503 Вызывает cef_string_set(src->standard_font_family.str, src->standard_font_family.length, &target->standard_font_family, copy)
506 Вызывает cef_string_set(src->fixed_font_family.str, src->fixed_font_family.length, &target->fixed_font_family, copy)
508 Вызывает cef_string_set(src->serif_font_family.str, src->serif_font_family.length, &target->serif_font_family, copy)
510 Вызывает cef_string_set(src->sans_serif_font_family.str, src->sans_serif_font_family.length, &target->sans_serif_font_family, copy)
513 Вызывает cef_string_set(src->cursive_font_family.str, src->cursive_font_family.length, &target->cursive_font_family, copy)
516 Вызывает cef_string_set(src->fantasy_font_family.str, src->fantasy_font_family.length, &target->fantasy_font_family, copy)
519 Вызывает cef_string_set(src->user_agent_product.str, src->user_agent_product.length, &target->user_agent_product, copy)
523 Записывает в target->default_font_size значение src->default_font_size
524 Записывает в target->default_fixed_font_size значение src->default_fixed_font_size
525 Записывает в target->minimum_font_size значение src->minimum_font_size
526 Записывает в target->minimum_logical_font_size значение src->minimum_logical_font_size
528 Вызывает cef_string_set(src->default_encoding.str, src->default_encoding.length, &target->default_encoding, copy)
531 Записывает в target->remote_fonts значение src->remote_fonts
532 Записывает в target->javascript значение src->javascript
533 Записывает в target->javascript_close_windows значение src->javascript_close_windows
534 Записывает в target->javascript_access_clipboard значение src->javascript_access_clipboard
535 Записывает в target->javascript_dom_paste значение src->javascript_dom_paste
536 Записывает в target->image_loading значение src->image_loading
537 Записывает в target->image_shrink_standalone_to_fit значение src->image_shrink_standalone_to_fit
539 Записывает в target->text_area_resize значение src->text_area_resize
540 Записывает в target->tab_to_links значение src->tab_to_links
541 Записывает в target->local_storage значение src->local_storage
542 Записывает в target->databases значение src->databases
543 Записывает в target->webgl значение src->webgl
545 Записывает в target->background_color значение src->background_color
547 Записывает в target->chrome_status_bubble значение src->chrome_status_bubble
548 Записывает в target->chrome_zoom_bubble значение src->chrome_zoom_bubble
```

<a id="sym-1776070"></a>

## CefURLPartsTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 560 · function

```
void CefURLPartsTraits::init(struct_type * s)
```

AST · строки 560–560

```
560 Пустое тело функции.
```

<a id="sym-1776071"></a>

## CefURLPartsTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 562 · function

```
void CefURLPartsTraits::clear(struct_type * s)
```

AST · строки 562–573

```
563 Вызывает cef_string_clear(&s->spec)
564 Вызывает cef_string_clear(&s->scheme)
565 Вызывает cef_string_clear(&s->username)
566 Вызывает cef_string_clear(&s->password)
567 Вызывает cef_string_clear(&s->host)
568 Вызывает cef_string_clear(&s->port)
569 Вызывает cef_string_clear(&s->origin)
570 Вызывает cef_string_clear(&s->path)
571 Вызывает cef_string_clear(&s->query)
572 Вызывает cef_string_clear(&s->fragment)
```

<a id="sym-1776072"></a>

## CefURLPartsTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 575 · function

```
void CefURLPartsTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 575–591

```
578 Вызывает cef_string_set(src->spec.str, src->spec.length, &target->spec, copy)
579 Вызывает cef_string_set(src->scheme.str, src->scheme.length, &target->scheme, copy)
580 Вызывает cef_string_set(src->username.str, src->username.length, &target->username, copy)
582 Вызывает cef_string_set(src->password.str, src->password.length, &target->password, copy)
584 Вызывает cef_string_set(src->host.str, src->host.length, &target->host, copy)
585 Вызывает cef_string_set(src->port.str, src->port.length, &target->port, copy)
586 Вызывает cef_string_set(src->origin.str, src->origin.length, &target->origin, copy)
587 Вызывает cef_string_set(src->path.str, src->path.length, &target->path, copy)
588 Вызывает cef_string_set(src->query.str, src->query.length, &target->query, copy)
589 Вызывает cef_string_set(src->fragment.str, src->fragment.length, &target->fragment, copy)
```

<a id="sym-1776073"></a>

## CefTouchHandleState::CefTouchHandleState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 604 · function

```
CefTouchHandleState::CefTouchHandleState()
```

AST · строки 604–604

```
604 Инициализирует — : cef_touch_handle_state_t{}
604 Пустое тело функции.
```

<a id="sym-1776074"></a>

## CefTouchHandleState::CefTouchHandleState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 605 · function

```
CefTouchHandleState::CefTouchHandleState(const cef_touch_handle_state_t & r)
```

AST · строки 605–606

```
606 Инициализирует — : cef_touch_handle_state_t(r)
606 Пустое тело функции.
```

<a id="sym-1776075"></a>

## CefCookieTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 612 · function

```
void CefCookieTraits::init(struct_type * s)
```

AST · строки 612–612

```
612 Пустое тело функции.
```

<a id="sym-1776076"></a>

## CefCookieTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 614 · function

```
void CefCookieTraits::clear(struct_type * s)
```

AST · строки 614–619

```
615 Вызывает cef_string_clear(&s->name)
616 Вызывает cef_string_clear(&s->value)
617 Вызывает cef_string_clear(&s->domain)
618 Вызывает cef_string_clear(&s->path)
```

<a id="sym-1776077"></a>

## CefCookieTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 621 · function

```
void CefCookieTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 621–636

```
624 Вызывает cef_string_set(src->name.str, src->name.length, &target->name, copy)
625 Вызывает cef_string_set(src->value.str, src->value.length, &target->value, copy)
626 Вызывает cef_string_set(src->domain.str, src->domain.length, &target->domain, copy)
627 Вызывает cef_string_set(src->path.str, src->path.length, &target->path, copy)
628 Записывает в target->secure значение src->secure
629 Записывает в target->httponly значение src->httponly
630 Записывает в target->creation значение src->creation
631 Записывает в target->last_access значение src->last_access
632 Записывает в target->has_expires значение src->has_expires
633 Записывает в target->expires значение src->expires
634 Записывает в target->same_site значение src->same_site
635 Записывает в target->priority значение src->priority
```

<a id="sym-1776078"></a>

## CefCursorInfo::CefCursorInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 649 · function

```
CefCursorInfo::CefCursorInfo()
```

AST · строки 649–649

```
649 Инициализирует — : cef_cursor_info_t{}
649 Пустое тело функции.
```

<a id="sym-1776079"></a>

## CefCursorInfo::CefCursorInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 650 · function

```
CefCursorInfo::CefCursorInfo(const cef_cursor_info_t & r)
```

AST · строки 650–650

```
650 Инициализирует — : cef_cursor_info_t(r)
650 Пустое тело функции.
```

<a id="sym-1776080"></a>

## CefPdfPrintSettingsTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 656 · function

```
void CefPdfPrintSettingsTraits::init(struct_type * s)
```

AST · строки 656–656

```
656 Пустое тело функции.
```

<a id="sym-1776081"></a>

## CefPdfPrintSettingsTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 658 · function

```
void CefPdfPrintSettingsTraits::clear(struct_type * s)
```

AST · строки 658–662

```
659 Вызывает cef_string_clear(&s->page_ranges)
660 Вызывает cef_string_clear(&s->header_template)
661 Вызывает cef_string_clear(&s->footer_template)
```

<a id="sym-1776082"></a>

## CefPdfPrintSettingsTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 664 · function

```
void CefPdfPrintSettingsTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 664–691

```
667 Записывает в target->landscape значение src->landscape
668 Записывает в target->print_background значение src->print_background
669 Записывает в target->scale значение src->scale
670 Записывает в target->paper_width значение src->paper_width
671 Записывает в target->paper_height значение src->paper_height
672 Записывает в target->prefer_css_page_size значение src->prefer_css_page_size
674 Записывает в target->margin_type значение src->margin_type
675 Записывает в target->margin_top значение src->margin_top
676 Записывает в target->margin_right значение src->margin_right
677 Записывает в target->margin_bottom значение src->margin_bottom
678 Записывает в target->margin_left значение src->margin_left
680 Вызывает cef_string_set(src->page_ranges.str, src->page_ranges.length, &target->page_ranges, copy)
683 Записывает в target->display_header_footer значение src->display_header_footer
684 Вызывает cef_string_set(src->header_template.str, src->header_template.length, &target->header_template, copy)
686 Вызывает cef_string_set(src->footer_template.str, src->footer_template.length, &target->footer_template, copy)
689 Записывает в target->generate_tagged_pdf значение src->generate_tagged_pdf
690 Записывает в target->generate_document_outline значение src->generate_document_outline
```

<a id="sym-1776083"></a>

## CefBoxLayoutSettings::CefBoxLayoutSettings

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 704 · function

```
CefBoxLayoutSettings::CefBoxLayoutSettings()
```

AST · строки 704–706

```
704 Инициализирует — : cef_box_layout_settings_t{}
705 Записывает в cross_axis_alignment значение CEF_AXIS_ALIGNMENT_STRETCH
```

<a id="sym-1776084"></a>

## CefBoxLayoutSettings::CefBoxLayoutSettings

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 707 · function

```
CefBoxLayoutSettings::CefBoxLayoutSettings(const cef_box_layout_settings_t & r)
```

AST · строки 707–708

```
708 Инициализирует — : cef_box_layout_settings_t(r)
708 Пустое тело функции.
```

<a id="sym-1776085"></a>

## CefCompositionUnderline::CefCompositionUnderline

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 716 · function

```
CefCompositionUnderline::CefCompositionUnderline()
```

AST · строки 716–716

```
716 Инициализирует — : cef_composition_underline_t{}
716 Пустое тело функции.
```

<a id="sym-1776086"></a>

## CefCompositionUnderline::CefCompositionUnderline

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 717 · function

```
CefCompositionUnderline::CefCompositionUnderline(const cef_composition_underline_t & r)
```

AST · строки 717–718

```
718 Инициализирует — : cef_composition_underline_t(r)
718 Пустое тело функции.
```

<a id="sym-1776087"></a>

## CefAudioParameters::CefAudioParameters

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 726 · function

```
CefAudioParameters::CefAudioParameters()
```

AST · строки 726–726

```
726 Инициализирует — : cef_audio_parameters_t{}
726 Пустое тело функции.
```

<a id="sym-1776088"></a>

## CefAudioParameters::CefAudioParameters

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 727 · function

```
CefAudioParameters::CefAudioParameters(const cef_audio_parameters_t & r)
```

AST · строки 727–728

```
728 Инициализирует — : cef_audio_parameters_t(r)
728 Пустое тело функции.
```

<a id="sym-1776089"></a>

## CefMediaSinkDeviceInfoTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 734 · function

```
void CefMediaSinkDeviceInfoTraits::init(struct_type * s)
```

AST · строки 734–734

```
734 Пустое тело функции.
```

<a id="sym-1776090"></a>

## CefMediaSinkDeviceInfoTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 736 · function

```
void CefMediaSinkDeviceInfoTraits::clear(struct_type * s)
```

AST · строки 736–739

```
737 Вызывает cef_string_clear(&s->ip_address)
738 Вызывает cef_string_clear(&s->model_name)
```

<a id="sym-1776091"></a>

## CefMediaSinkDeviceInfoTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 741 · function

```
void CefMediaSinkDeviceInfoTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 741–749

```
744 Вызывает cef_string_set(src->ip_address.str, src->ip_address.length, &target->ip_address, copy)
746 Записывает в target->port значение src->port
747 Вызывает cef_string_set(src->model_name.str, src->model_name.length, &target->model_name, copy)
```

<a id="sym-1776092"></a>

## CefAcceleratedPaintInfo::CefAcceleratedPaintInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 762 · function

```
CefAcceleratedPaintInfo::CefAcceleratedPaintInfo()
```

AST · строки 762–762

```
762 Инициализирует — : cef_accelerated_paint_info_t{}
762 Пустое тело функции.
```

<a id="sym-1776093"></a>

## CefAcceleratedPaintInfo::CefAcceleratedPaintInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 763 · function

```
CefAcceleratedPaintInfo::CefAcceleratedPaintInfo(const cef_accelerated_paint_info_t & r)
```

AST · строки 763–764

```
764 Инициализирует — : cef_accelerated_paint_info_t(r)
764 Пустое тело функции.
```

<a id="sym-1776094"></a>

## CefTaskInfoTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 770 · function

```
void CefTaskInfoTraits::init(struct_type * s)
```

AST · строки 770–770

```
770 Пустое тело функции.
```

<a id="sym-1776095"></a>

## CefTaskInfoTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 772 · function

```
void CefTaskInfoTraits::clear(struct_type * s)
```

Передаёт управление cef_string_clear с аргументами &s->title. Сам вызов записан как отдельная инструкция.

AST · строки 772–772

```
772 Вызывает cef_string_clear(&s->title)
```

<a id="sym-1776096"></a>

## CefTaskInfoTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 774 · function

```
void CefTaskInfoTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 774–786

```
777 Записывает в target->id значение src->id
778 Записывает в target->type значение src->type
779 Записывает в target->is_killable значение src->is_killable
780 Вызывает cef_string_set(src->title.str, src->title.length, &target->title, copy)
781 Записывает в target->cpu_usage значение src->cpu_usage
782 Записывает в target->number_of_processors значение src->number_of_processors
783 Записывает в target->memory значение src->memory
784 Записывает в target->gpu_memory значение src->gpu_memory
785 Записывает в target->is_gpu_memory_inflated значение src->is_gpu_memory_inflated
```

<a id="sym-1776097"></a>

## CefLinuxWindowPropertiesTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 797 · function

```
void CefLinuxWindowPropertiesTraits::init(struct_type * s)
```

AST · строки 797–797

```
797 Пустое тело функции.
```

<a id="sym-1776098"></a>

## CefLinuxWindowPropertiesTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 799 · function

```
void CefLinuxWindowPropertiesTraits::clear(struct_type * s)
```

AST · строки 799–804

```
800 Вызывает cef_string_clear(&s->wayland_app_id)
801 Вызывает cef_string_clear(&s->wm_class_class)
802 Вызывает cef_string_clear(&s->wm_class_name)
803 Вызывает cef_string_clear(&s->wm_role_name)
```

<a id="sym-1776099"></a>

## CefLinuxWindowPropertiesTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/internal/cef_types_wrappers.h, строка 806 · function

```
void CefLinuxWindowPropertiesTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 806–817

```
809 Вызывает cef_string_set(src->wayland_app_id.str, src->wayland_app_id.length, &target->wayland_app_id, copy)
811 Вызывает cef_string_set(src->wm_class_class.str, src->wm_class_class.length, &target->wm_class_class, copy)
813 Вызывает cef_string_set(src->wm_class_name.str, src->wm_class_name.length, &target->wm_class_name, copy)
815 Вызывает cef_string_set(src->wm_role_name.str, src->wm_role_name.length, &target->wm_role_name, copy)
```

<a id="sym-1776100"></a>

## CefExecuteJavaScriptWithUserGestureForTests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_test_helpers.h, строка 58 · prototype

```
void CefExecuteJavaScriptWithUserGestureForTests(CefRefPtr<CefFrame> frame,const CefString & javascript)
```

Комментарий исходника

```
--cef(optional_param=javascript)--
```

<a id="sym-1776101"></a>

## CefSetDataDirectoryForTests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_test_helpers.h, строка 68 · prototype

```
void CefSetDataDirectoryForTests(const CefString & dir)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776102"></a>

## CefIsFeatureEnabledForTests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_test_helpers.h, строка 76 · prototype

```
bool CefIsFeatureEnabledForTests(const CefString & feature_name)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776103"></a>

## CefTestServer::CreateAndStart

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_test_server.h, строка 89 · prototype

```
CefRefPtr<CefTestServer> CefTestServer::CreateAndStart(uint16_t port,bool https_server,cef_test_cert_type_t https_cert_type,CefRefPtr<CefTestServerHandler> handler)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776104"></a>

## CefTestServer::Stop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_test_server.h, строка 101 · prototype

```
void CefTestServer::Stop()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776105"></a>

## CefTestServer::GetOrigin

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_test_server.h, строка 108 · prototype

```
CefString CefTestServer::GetOrigin()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776106"></a>

## CefTestServerHandler::OnTestServerRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_test_server.h, строка 127 · prototype

```
bool CefTestServerHandler::OnTestServerRequest(CefRefPtr<CefTestServer> server,CefRefPtr<CefRequest> request,CefRefPtr<CefTestServerConnection> connection)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776107"></a>

## CefTestServerConnection::SendHttp200Response

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_test_server.h, строка 150 · prototype

```
void CefTestServerConnection::SendHttp200Response(const CefString & content_type,const void * data,size_t data_size)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776108"></a>

## CefTestServerConnection::SendHttp404Response

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_test_server.h, строка 159 · prototype

```
void CefTestServerConnection::SendHttp404Response()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776109"></a>

## CefTestServerConnection::SendHttp500Response

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_test_server.h, строка 167 · prototype

```
void CefTestServerConnection::SendHttp500Response(const CefString & error_message)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776110"></a>

## CefTestServerConnection::SendHttpResponse

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_test_server.h, строка 178 · prototype

```
void CefTestServerConnection::SendHttpResponse(int response_code,const CefString & content_type,const void * data,size_t data_size,const HeaderMap & extra_headers)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776111"></a>

## CefTranslatorTest::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 93 · prototype

```
CefRefPtr<CefTranslatorTest> CefTranslatorTest::Create()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776112"></a>

## CefTranslatorTest::GetVoid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 101 · prototype

```
void CefTranslatorTest::GetVoid()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776113"></a>

## CefTranslatorTest::GetBool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 107 · prototype

```
bool CefTranslatorTest::GetBool()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776114"></a>

## CefTranslatorTest::GetInt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 113 · prototype

```
int CefTranslatorTest::GetInt()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776115"></a>

## CefTranslatorTest::GetDouble

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 119 · prototype

```
double CefTranslatorTest::GetDouble()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776116"></a>

## CefTranslatorTest::GetLong

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 125 · prototype

```
long CefTranslatorTest::GetLong()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776117"></a>

## CefTranslatorTest::GetSizet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 131 · prototype

```
size_t CefTranslatorTest::GetSizet()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776118"></a>

## CefTranslatorTest::SetVoid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 137 · prototype

```
bool CefTranslatorTest::SetVoid()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776119"></a>

## CefTranslatorTest::SetBool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 143 · prototype

```
bool CefTranslatorTest::SetBool(bool val)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776120"></a>

## CefTranslatorTest::SetInt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 149 · prototype

```
bool CefTranslatorTest::SetInt(int val)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776121"></a>

## CefTranslatorTest::SetDouble

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 155 · prototype

```
bool CefTranslatorTest::SetDouble(double val)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776122"></a>

## CefTranslatorTest::SetLong

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 161 · prototype

```
bool CefTranslatorTest::SetLong(long val)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776123"></a>

## CefTranslatorTest::SetSizet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 167 · prototype

```
bool CefTranslatorTest::SetSizet(size_t val)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776124"></a>

## CefTranslatorTest::SetIntList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 178 · prototype

```
bool CefTranslatorTest::SetIntList(const std::vector<int> & val)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776125"></a>

## CefTranslatorTest::GetIntListByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 184 · prototype

```
bool CefTranslatorTest::GetIntListByRef(IntList & val)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776126"></a>

## CefTranslatorTest::GetIntListSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 190 · prototype

```
size_t CefTranslatorTest::GetIntListSize()
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776127"></a>

## CefTranslatorTest::GetString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 198 · prototype

```
CefString CefTranslatorTest::GetString()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776128"></a>

## CefTranslatorTest::SetString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 204 · prototype

```
bool CefTranslatorTest::SetString(const CefString & val)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776129"></a>

## CefTranslatorTest::GetStringByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 210 · prototype

```
void CefTranslatorTest::GetStringByRef(CefString & val)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776130"></a>

## CefTranslatorTest::SetStringList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 221 · prototype

```
bool CefTranslatorTest::SetStringList(const std::vector<CefString> & val)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776131"></a>

## CefTranslatorTest::GetStringListByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 227 · prototype

```
bool CefTranslatorTest::GetStringListByRef(StringList & val)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776132"></a>

## CefTranslatorTest::SetStringMap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 238 · prototype

```
bool CefTranslatorTest::SetStringMap(const StringMap & val)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776133"></a>

## CefTranslatorTest::GetStringMapByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 244 · prototype

```
bool CefTranslatorTest::GetStringMapByRef(std::map<CefString,CefString> & val)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776134"></a>

## CefTranslatorTest::SetStringMultimap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 255 · prototype

```
bool CefTranslatorTest::SetStringMultimap(const std::multimap<CefString,CefString> & val)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776135"></a>

## CefTranslatorTest::GetStringMultimapByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 262 · prototype

```
bool CefTranslatorTest::GetStringMultimapByRef(StringMultimap & val)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776136"></a>

## CefTranslatorTest::GetPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 270 · prototype

```
CefPoint CefTranslatorTest::GetPoint()
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776137"></a>

## CefTranslatorTest::SetPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 276 · prototype

```
bool CefTranslatorTest::SetPoint(const CefPoint & val)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776138"></a>

## CefTranslatorTest::GetPointByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 282 · prototype

```
void CefTranslatorTest::GetPointByRef(CefPoint & val)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776139"></a>

## CefTranslatorTest::SetPointList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 293 · prototype

```
bool CefTranslatorTest::SetPointList(const std::vector<CefPoint> & val)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776140"></a>

## CefTranslatorTest::GetPointListByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 299 · prototype

```
bool CefTranslatorTest::GetPointListByRef(PointList & val)
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776141"></a>

## CefTranslatorTest::GetPointListSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 305 · prototype

```
size_t CefTranslatorTest::GetPointListSize()
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776142"></a>

## CefTranslatorTest::GetRefPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 313 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibrary> CefTranslatorTest::GetRefPtrLibrary(int val)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776143"></a>

## CefTranslatorTest::SetRefPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 322 · prototype

```
int CefTranslatorTest::SetRefPtrLibrary(CefRefPtr<CefTranslatorTestRefPtrLibrary> val)
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776144"></a>

## CefTranslatorTest::SetRefPtrLibraryAndReturn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 330 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibrary> CefTranslatorTest::SetRefPtrLibraryAndReturn(CefRefPtr<CefTranslatorTestRefPtrLibrary> val)
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776145"></a>

## CefTranslatorTest::SetChildRefPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 339 · prototype

```
int CefTranslatorTest::SetChildRefPtrLibrary(CefRefPtr<CefTranslatorTestRefPtrLibraryChild> val)
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776146"></a>

## CefTranslatorTest::SetChildRefPtrLibraryAndReturnParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 348 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibrary> CefTranslatorTest::SetChildRefPtrLibraryAndReturnParent(CefRefPtr<CefTranslatorTestRefPtrLibraryChild> val)
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776147"></a>

## CefTranslatorTest::SetRefPtrLibraryList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 361 · prototype

```
bool CefTranslatorTest::SetRefPtrLibraryList(const std::vector<CefRefPtr<CefTranslatorTestRefPtrLibrary>> & val,int val1,int val2)
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776148"></a>

## CefTranslatorTest::GetRefPtrLibraryListByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 370 · prototype

```
bool CefTranslatorTest::GetRefPtrLibraryListByRef(RefPtrLibraryList & val,int val1,int val2)
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776149"></a>

## CefTranslatorTest::GetRefPtrLibraryListSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 378 · prototype

```
size_t CefTranslatorTest::GetRefPtrLibraryListSize()
```

Явное объявление · строки 378–378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776150"></a>

## CefTranslatorTest::SetRefPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 388 · prototype

```
int CefTranslatorTest::SetRefPtrClient(CefRefPtr<CefTranslatorTestRefPtrClient> val)
```

Явное объявление · строки 388–388

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776151"></a>

## CefTranslatorTest::SetRefPtrClientAndReturn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 395 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrClient> CefTranslatorTest::SetRefPtrClientAndReturn(CefRefPtr<CefTranslatorTestRefPtrClient> val)
```

Явное объявление · строки 395–395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776152"></a>

## CefTranslatorTest::SetChildRefPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 404 · prototype

```
int CefTranslatorTest::SetChildRefPtrClient(CefRefPtr<CefTranslatorTestRefPtrClientChild> val)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776153"></a>

## CefTranslatorTest::SetChildRefPtrClientAndReturnParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 413 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrClient> CefTranslatorTest::SetChildRefPtrClientAndReturnParent(CefRefPtr<CefTranslatorTestRefPtrClientChild> val)
```

Явное объявление · строки 413–413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776154"></a>

## CefTranslatorTest::SetRefPtrClientList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 426 · prototype

```
bool CefTranslatorTest::SetRefPtrClientList(const std::vector<CefRefPtr<CefTranslatorTestRefPtrClient>> & val,int val1,int val2)
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776155"></a>

## CefTranslatorTest::GetRefPtrClientListByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 435 · prototype

```
bool CefTranslatorTest::GetRefPtrClientListByRef(RefPtrClientList & val,CefRefPtr<CefTranslatorTestRefPtrClient> val1,CefRefPtr<CefTranslatorTestRefPtrClient> val2)
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776156"></a>

## CefTranslatorTest::GetRefPtrClientListSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 444 · prototype

```
size_t CefTranslatorTest::GetRefPtrClientListSize()
```

Явное объявление · строки 444–444

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776157"></a>

## CefTranslatorTest::GetOwnPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 452 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibrary> CefTranslatorTest::GetOwnPtrLibrary(int val)
```

Явное объявление · строки 452–452

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776158"></a>

## CefTranslatorTest::SetOwnPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 461 · prototype

```
int CefTranslatorTest::SetOwnPtrLibrary(CefOwnPtr<CefTranslatorTestScopedLibrary> val)
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776159"></a>

## CefTranslatorTest::SetOwnPtrLibraryAndReturn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 469 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibrary> CefTranslatorTest::SetOwnPtrLibraryAndReturn(CefOwnPtr<CefTranslatorTestScopedLibrary> val)
```

Явное объявление · строки 469–469

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776160"></a>

## CefTranslatorTest::SetChildOwnPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 478 · prototype

```
int CefTranslatorTest::SetChildOwnPtrLibrary(CefOwnPtr<CefTranslatorTestScopedLibraryChild> val)
```

Явное объявление · строки 478–478

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776161"></a>

## CefTranslatorTest::SetChildOwnPtrLibraryAndReturnParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 487 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibrary> CefTranslatorTest::SetChildOwnPtrLibraryAndReturnParent(CefOwnPtr<CefTranslatorTestScopedLibraryChild> val)
```

Явное объявление · строки 487–487

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776162"></a>

## CefTranslatorTest::SetOwnPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 498 · prototype

```
int CefTranslatorTest::SetOwnPtrClient(CefOwnPtr<CefTranslatorTestScopedClient> val)
```

Явное объявление · строки 498–498

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776163"></a>

## CefTranslatorTest::SetOwnPtrClientAndReturn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 505 · prototype

```
CefOwnPtr<CefTranslatorTestScopedClient> CefTranslatorTest::SetOwnPtrClientAndReturn(CefOwnPtr<CefTranslatorTestScopedClient> val)
```

Явное объявление · строки 505–505

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776164"></a>

## CefTranslatorTest::SetChildOwnPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 514 · prototype

```
int CefTranslatorTest::SetChildOwnPtrClient(CefOwnPtr<CefTranslatorTestScopedClientChild> val)
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776165"></a>

## CefTranslatorTest::SetChildOwnPtrClientAndReturnParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 523 · prototype

```
CefOwnPtr<CefTranslatorTestScopedClient> CefTranslatorTest::SetChildOwnPtrClientAndReturnParent(CefOwnPtr<CefTranslatorTestScopedClientChild> val)
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776166"></a>

## CefTranslatorTest::SetRawPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 534 · prototype

```
int CefTranslatorTest::SetRawPtrLibrary(CefRawPtr<CefTranslatorTestScopedLibrary> val)
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776167"></a>

## CefTranslatorTest::SetChildRawPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 543 · prototype

```
int CefTranslatorTest::SetChildRawPtrLibrary(CefRawPtr<CefTranslatorTestScopedLibraryChild> val)
```

Явное объявление · строки 543–543

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776168"></a>

## CefTranslatorTest::SetRawPtrLibraryList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 556 · prototype

```
bool CefTranslatorTest::SetRawPtrLibraryList(const std::vector<CefRawPtr<CefTranslatorTestScopedLibrary>> & val,int val1,int val2)
```

Явное объявление · строки 556–556

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776169"></a>

## CefTranslatorTest::SetRawPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 569 · prototype

```
int CefTranslatorTest::SetRawPtrClient(CefRawPtr<CefTranslatorTestScopedClient> val)
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776170"></a>

## CefTranslatorTest::SetChildRawPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 577 · prototype

```
int CefTranslatorTest::SetChildRawPtrClient(CefRawPtr<CefTranslatorTestScopedClientChild> val)
```

Явное объявление · строки 577–577

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776171"></a>

## CefTranslatorTest::SetRawPtrClientList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 590 · prototype

```
bool CefTranslatorTest::SetRawPtrClientList(const std::vector<CefRawPtr<CefTranslatorTestScopedClient>> & val,int val1,int val2)
```

Явное объявление · строки 590–590

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776172"></a>

## CefTranslatorTestRefPtrLibrary::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 606 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibrary> CefTranslatorTestRefPtrLibrary::Create(int value)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776173"></a>

## CefTranslatorTestRefPtrLibrary::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 612 · prototype

```
int CefTranslatorTestRefPtrLibrary::GetValue()
```

Явное объявление · строки 612–612

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776174"></a>

## CefTranslatorTestRefPtrLibrary::SetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 618 · prototype

```
void CefTranslatorTestRefPtrLibrary::SetValue(int value)
```

Явное объявление · строки 618–618

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776175"></a>

## CefTranslatorTestRefPtrLibraryChild::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 632 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibraryChild> CefTranslatorTestRefPtrLibraryChild::Create(int value,int other_value)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776176"></a>

## CefTranslatorTestRefPtrLibraryChild::GetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 639 · prototype

```
int CefTranslatorTestRefPtrLibraryChild::GetOtherValue()
```

Явное объявление · строки 639–639

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776177"></a>

## CefTranslatorTestRefPtrLibraryChild::SetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 645 · prototype

```
void CefTranslatorTestRefPtrLibraryChild::SetOtherValue(int value)
```

Явное объявление · строки 645–645

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776178"></a>

## CefTranslatorTestRefPtrLibraryChildChild::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 660 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibraryChildChild> CefTranslatorTestRefPtrLibraryChildChild::Create(int value,int other_value,int other_other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776179"></a>

## CefTranslatorTestRefPtrLibraryChildChild::GetOtherOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 666 · prototype

```
int CefTranslatorTestRefPtrLibraryChildChild::GetOtherOtherValue()
```

Явное объявление · строки 666–666

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776180"></a>

## CefTranslatorTestRefPtrLibraryChildChild::SetOtherOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 672 · prototype

```
void CefTranslatorTestRefPtrLibraryChildChild::SetOtherOtherValue(int value)
```

Явное объявление · строки 672–672

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776181"></a>

## CefTranslatorTestRefPtrClient::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 685 · prototype

```
int CefTranslatorTestRefPtrClient::GetValue()
```

Явное объявление · строки 685–685

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776182"></a>

## CefTranslatorTestRefPtrClientChild::GetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 699 · prototype

```
int CefTranslatorTestRefPtrClientChild::GetOtherValue()
```

Явное объявление · строки 699–699

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776183"></a>

## CefTranslatorTestScopedLibrary::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 712 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibrary> CefTranslatorTestScopedLibrary::Create(int value)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776184"></a>

## CefTranslatorTestScopedLibrary::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 718 · prototype

```
int CefTranslatorTestScopedLibrary::GetValue()
```

Явное объявление · строки 718–718

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776185"></a>

## CefTranslatorTestScopedLibrary::SetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 724 · prototype

```
void CefTranslatorTestScopedLibrary::SetValue(int value)
```

Явное объявление · строки 724–724

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776186"></a>

## CefTranslatorTestScopedLibraryChild::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 738 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibraryChild> CefTranslatorTestScopedLibraryChild::Create(int value,int other_value)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776187"></a>

## CefTranslatorTestScopedLibraryChild::GetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 745 · prototype

```
int CefTranslatorTestScopedLibraryChild::GetOtherValue()
```

Явное объявление · строки 745–745

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776188"></a>

## CefTranslatorTestScopedLibraryChild::SetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 751 · prototype

```
void CefTranslatorTestScopedLibraryChild::SetOtherValue(int value)
```

Явное объявление · строки 751–751

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776189"></a>

## CefTranslatorTestScopedLibraryChildChild::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 766 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibraryChildChild> CefTranslatorTestScopedLibraryChildChild::Create(int value,int other_value,int other_other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776190"></a>

## CefTranslatorTestScopedLibraryChildChild::GetOtherOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 772 · prototype

```
int CefTranslatorTestScopedLibraryChildChild::GetOtherOtherValue()
```

Явное объявление · строки 772–772

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776191"></a>

## CefTranslatorTestScopedLibraryChildChild::SetOtherOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 778 · prototype

```
void CefTranslatorTestScopedLibraryChildChild::SetOtherOtherValue(int value)
```

Явное объявление · строки 778–778

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776192"></a>

## CefTranslatorTestScopedClient::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 791 · prototype

```
int CefTranslatorTestScopedClient::GetValue()
```

Явное объявление · строки 791–791

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776193"></a>

## CefTranslatorTestScopedClientChild::GetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/test/cef_translator_test.h, строка 805 · prototype

```
int CefTranslatorTestScopedClientChild::GetOtherValue()
```

Явное объявление · строки 805–805

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776194"></a>

## CefBoxLayout::SetFlexForView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_box_layout.h, строка 64 · prototype

```
void CefBoxLayout::SetFlexForView(CefRefPtr<CefView> view,int flex)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776195"></a>

## CefBoxLayout::ClearFlexForView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_box_layout.h, строка 71 · prototype

```
void CefBoxLayout::ClearFlexForView(CefRefPtr<CefView> view)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776196"></a>

## CefBrowserView::CreateBrowserView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_browser_view.h, строка 62 · prototype

```
CefRefPtr<CefBrowserView> CefBrowserView::CreateBrowserView(CefRefPtr<CefClient> client,const CefString & url,const CefBrowserSettings & settings,CefRefPtr<CefDictionaryValue> extra_info,CefRefPtr<CefRequestContext> request_context,CefRefPtr<CefBrowserViewDelegate> delegate)
```

Комментарий исходника

```
--cef(optional_param=client,optional_param=url,
optional_param=request_context,optional_param=delegate,
optional_param=extra_info)--
```

<a id="sym-1776197"></a>

## CefBrowserView::GetForBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_browser_view.h, строка 74 · prototype

```
CefRefPtr<CefBrowserView> CefBrowserView::GetForBrowser(CefRefPtr<CefBrowser> browser)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776198"></a>

## CefBrowserView::GetBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_browser_view.h, строка 81 · prototype

```
CefRefPtr<CefBrowser> CefBrowserView::GetBrowser()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776199"></a>

## CefBrowserView::GetChromeToolbar

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_browser_view.h, строка 92 · prototype

```
CefRefPtr<CefView> CefBrowserView::GetChromeToolbar()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776200"></a>

## CefBrowserView::SetPreferAccelerators

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_browser_view.h, строка 109 · prototype

```
void CefBrowserView::SetPreferAccelerators(bool prefer_accelerators)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776201"></a>

## CefBrowserView::GetRuntimeStyle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_browser_view.h, строка 116 · prototype

```
cef_runtime_style_t CefBrowserView::GetRuntimeStyle()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776202"></a>

## CefBrowserViewDelegate::OnBrowserCreated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_browser_view_delegate.h, строка 64 · function

```
void CefBrowserViewDelegate::OnBrowserCreated(CefRefPtr<CefBrowserView> browser_view,CefRefPtr<CefBrowser> browser)
```

AST · строки 64–65

```
65 Пустое тело функции.
```

<a id="sym-1776203"></a>

## CefBrowserViewDelegate::OnBrowserDestroyed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_browser_view_delegate.h, строка 74 · function

```
void CefBrowserViewDelegate::OnBrowserDestroyed(CefRefPtr<CefBrowserView> browser_view,CefRefPtr<CefBrowser> browser)
```

AST · строки 74–75

```
75 Пустое тело функции.
```

<a id="sym-1776204"></a>

## CefBrowserViewDelegate::GetDelegateForPopupBrowserView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_browser_view_delegate.h, строка 85 · function

```
CefRefPtr<CefBrowserViewDelegate> CefBrowserViewDelegate::GetDelegateForPopupBrowserView(CefRefPtr<CefBrowserView> browser_view,const CefBrowserSettings & settings,CefRefPtr<CefClient> client,bool is_devtools)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 85–91

```
90 Возвращает this
```

<a id="sym-1776205"></a>

## CefBrowserViewDelegate::OnPopupBrowserViewCreated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_browser_view_delegate.h, строка 103 · function

```
bool CefBrowserViewDelegate::OnPopupBrowserViewCreated(CefRefPtr<CefBrowserView> browser_view,CefRefPtr<CefBrowserView> popup_browser_view,bool is_devtools)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–108

```
107 Возвращает false
```

<a id="sym-1776206"></a>

## CefBrowserViewDelegate::GetChromeToolbarType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_browser_view_delegate.h, строка 116 · function

```
ChromeToolbarType CefBrowserViewDelegate::GetChromeToolbarType(CefRefPtr<CefBrowserView> browser_view)
```

AST · строки 116–119

```
118 Возвращает CEF_CTT_NONE
```

<a id="sym-1776207"></a>

## CefBrowserViewDelegate::UseFramelessWindowForPictureInPicture

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_browser_view_delegate.h, строка 127 · function

```
bool CefBrowserViewDelegate::UseFramelessWindowForPictureInPicture(CefRefPtr<CefBrowserView> browser_view)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–130

```
129 Возвращает false
```

<a id="sym-1776208"></a>

## CefBrowserViewDelegate::OnGestureCommand

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_browser_view_delegate.h, строка 139 · function

```
bool CefBrowserViewDelegate::OnGestureCommand(CefRefPtr<CefBrowserView> browser_view,cef_gesture_command_t gesture_command)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 139–142

```
141 Возвращает false
```

<a id="sym-1776209"></a>

## CefBrowserViewDelegate::GetBrowserRuntimeStyle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_browser_view_delegate.h, строка 149 · function

```
cef_runtime_style_t CefBrowserViewDelegate::GetBrowserRuntimeStyle()
```

AST · строки 149–151

```
150 Возвращает CEF_RUNTIME_STYLE_DEFAULT
```

<a id="sym-1776210"></a>

## CefButton::AsLabelButton

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_button.h, строка 57 · prototype

```
CefRefPtr<CefLabelButton> CefButton::AsLabelButton()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776211"></a>

## CefButton::SetState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_button.h, строка 63 · prototype

```
void CefButton::SetState(cef_button_state_t state)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776212"></a>

## CefButton::GetState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_button.h, строка 69 · prototype

```
cef_button_state_t CefButton::GetState()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776213"></a>

## CefButton::SetInkDropEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_button.h, строка 75 · prototype

```
void CefButton::SetInkDropEnabled(bool enabled)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776214"></a>

## CefButton::SetTooltipText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_button.h, строка 82 · prototype

```
void CefButton::SetTooltipText(const CefString & tooltip_text)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776215"></a>

## CefButton::SetAccessibleName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_button.h, строка 89 · prototype

```
void CefButton::SetAccessibleName(const CefString & name)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776216"></a>

## CefButtonDelegate::OnButtonPressed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_button_delegate.h, строка 56 · prototype

```
void CefButtonDelegate::OnButtonPressed(CefRefPtr<CefButton> button)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776217"></a>

## CefButtonDelegate::OnButtonStateChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_button_delegate.h, строка 62 · function

```
void CefButtonDelegate::OnButtonStateChanged(CefRefPtr<CefButton> button)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1776218"></a>

## CefDisplay::GetPrimaryDisplay

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_display.h, строка 60 · prototype

```
CefRefPtr<CefDisplay> CefDisplay::GetPrimaryDisplay()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776219"></a>

## CefDisplay::GetDisplayNearestPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_display.h, строка 67 · prototype

```
CefRefPtr<CefDisplay> CefDisplay::GetDisplayNearestPoint(const CefPoint & point,bool input_pixel_coords)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776220"></a>

## CefDisplay::GetDisplayMatchingBounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_display.h, строка 76 · prototype

```
CefRefPtr<CefDisplay> CefDisplay::GetDisplayMatchingBounds(const CefRect & bounds,bool input_pixel_coords)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776221"></a>

## CefDisplay::GetDisplayCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_display.h, строка 85 · prototype

```
size_t CefDisplay::GetDisplayCount()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776222"></a>

## CefDisplay::GetAllDisplays

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_display.h, строка 92 · prototype

```
void CefDisplay::GetAllDisplays(std::vector<CefRefPtr<CefDisplay>> & displays)
```

Комментарий исходника

```
--cef(count_func=displays:GetDisplayCount)--
```

<a id="sym-1776223"></a>

## CefDisplay::ConvertScreenPointToPixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_display.h, строка 99 · prototype

```
CefPoint CefDisplay::ConvertScreenPointToPixels(const CefPoint & point)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776224"></a>

## CefDisplay::ConvertScreenPointFromPixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_display.h, строка 106 · prototype

```
CefPoint CefDisplay::ConvertScreenPointFromPixels(const CefPoint & point)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776225"></a>

## CefDisplay::ConvertScreenRectToPixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_display.h, строка 113 · prototype

```
CefRect CefDisplay::ConvertScreenRectToPixels(const CefRect & rect)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776226"></a>

## CefDisplay::ConvertScreenRectFromPixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_display.h, строка 120 · prototype

```
CefRect CefDisplay::ConvertScreenRectFromPixels(const CefRect & rect)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1776227"></a>

## CefDisplay::GetID

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_display.h, строка 126 · prototype

```
int64_t CefDisplay::GetID()
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776228"></a>

## CefDisplay::GetDeviceScaleFactor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_display.h, строка 135 · prototype

```
float CefDisplay::GetDeviceScaleFactor()
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776229"></a>

## CefDisplay::ConvertPointToPixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_display.h, строка 142 · prototype

```
void CefDisplay::ConvertPointToPixels(CefPoint & point)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776230"></a>

## CefDisplay::ConvertPointFromPixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_display.h, строка 149 · prototype

```
void CefDisplay::ConvertPointFromPixels(CefPoint & point)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776231"></a>

## CefDisplay::GetBounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_display.h, строка 156 · prototype

```
CefRect CefDisplay::GetBounds()
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776232"></a>

## CefDisplay::GetWorkArea

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_display.h, строка 163 · prototype

```
CefRect CefDisplay::GetWorkArea()
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776233"></a>

## CefDisplay::GetRotation

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_display.h, строка 169 · prototype

```
int CefDisplay::GetRotation()
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776234"></a>

## CefLabelButton::CreateLabelButton

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_label_button.h, строка 60 · prototype

```
CefRefPtr<CefLabelButton> CefLabelButton::CreateLabelButton(CefRefPtr<CefButtonDelegate> delegate,const CefString & text)
```

Комментарий исходника

```
--cef(optional_param=text)--
```

<a id="sym-1776235"></a>

## CefLabelButton::AsMenuButton

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_label_button.h, строка 69 · prototype

```
CefRefPtr<CefMenuButton> CefLabelButton::AsMenuButton()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776236"></a>

## CefLabelButton::SetText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_label_button.h, строка 76 · prototype

```
void CefLabelButton::SetText(const CefString & text)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776237"></a>

## CefLabelButton::GetText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_label_button.h, строка 82 · prototype

```
CefString CefLabelButton::GetText()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776238"></a>

## CefLabelButton::SetImage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_label_button.h, строка 90 · prototype

```
void CefLabelButton::SetImage(cef_button_state_t button_state,CefRefPtr<CefImage> image)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776239"></a>

## CefLabelButton::GetImage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_label_button.h, строка 98 · prototype

```
CefRefPtr<CefImage> CefLabelButton::GetImage(cef_button_state_t button_state)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776240"></a>

## CefLabelButton::SetTextColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_label_button.h, строка 104 · prototype

```
void CefLabelButton::SetTextColor(cef_button_state_t for_state,cef_color_t color)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776241"></a>

## CefLabelButton::SetEnabledTextColors

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_label_button.h, строка 111 · prototype

```
void CefLabelButton::SetEnabledTextColors(cef_color_t color)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776242"></a>

## CefLabelButton::SetFontList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_label_button.h, строка 126 · prototype

```
void CefLabelButton::SetFontList(const CefString & font_list)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776243"></a>

## CefLabelButton::SetHorizontalAlignment

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_label_button.h, строка 133 · prototype

```
void CefLabelButton::SetHorizontalAlignment(cef_horizontal_alignment_t alignment)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776244"></a>

## CefLabelButton::SetMinimumSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_label_button.h, строка 139 · prototype

```
void CefLabelButton::SetMinimumSize(const CefSize & size)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776245"></a>

## CefLabelButton::SetMaximumSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_label_button.h, строка 145 · prototype

```
void CefLabelButton::SetMaximumSize(const CefSize & size)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776246"></a>

## CefLayout::AsBoxLayout

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_layout.h, строка 58 · prototype

```
CefRefPtr<CefBoxLayout> CefLayout::AsBoxLayout()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776247"></a>

## CefLayout::AsFillLayout

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_layout.h, строка 64 · prototype

```
CefRefPtr<CefFillLayout> CefLayout::AsFillLayout()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776248"></a>

## CefLayout::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_layout.h, строка 70 · prototype

```
bool CefLayout::IsValid()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776249"></a>

## CefMenuButton::CreateMenuButton

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_menu_button.h, строка 65 · prototype

```
CefRefPtr<CefMenuButton> CefMenuButton::CreateMenuButton(CefRefPtr<CefMenuButtonDelegate> delegate,const CefString & text)
```

Комментарий исходника

```
--cef(optional_param=text)--
```

<a id="sym-1776250"></a>

## CefMenuButton::ShowMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_menu_button.h, строка 76 · prototype

```
void CefMenuButton::ShowMenu(CefRefPtr<CefMenuModel> menu_model,const CefPoint & screen_point,cef_menu_anchor_position_t anchor_position)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776251"></a>

## CefMenuButton::TriggerMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_menu_button.h, строка 85 · prototype

```
void CefMenuButton::TriggerMenu()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776252"></a>

## CefMenuButtonDelegate::OnMenuButtonPressed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_menu_button_delegate.h, строка 66 · prototype

```
void CefMenuButtonDelegate::OnMenuButtonPressed(CefRefPtr<CefMenuButton> menu_button,const CefPoint & screen_point,CefRefPtr<CefMenuButtonPressedLock> button_pressed_lock)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776253"></a>

## CefOverlayController::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 60 · prototype

```
bool CefOverlayController::IsValid()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776254"></a>

## CefOverlayController::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 66 · prototype

```
bool CefOverlayController::IsSame(CefRefPtr<CefOverlayController> that)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776255"></a>

## CefOverlayController::GetContentsView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 72 · prototype

```
CefRefPtr<CefView> CefOverlayController::GetContentsView()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776256"></a>

## CefOverlayController::GetWindow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 79 · prototype

```
CefRefPtr<CefWindow> CefOverlayController::GetWindow()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776257"></a>

## CefOverlayController::GetDockingMode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 85 · prototype

```
cef_docking_mode_t CefOverlayController::GetDockingMode()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776258"></a>

## CefOverlayController::Destroy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 91 · prototype

```
void CefOverlayController::Destroy()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776259"></a>

## CefOverlayController::SetBounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 104 · prototype

```
void CefOverlayController::SetBounds(const CefRect & bounds)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776260"></a>

## CefOverlayController::GetBounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 111 · prototype

```
CefRect CefOverlayController::GetBounds()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776261"></a>

## CefOverlayController::GetBoundsInScreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 118 · prototype

```
CefRect CefOverlayController::GetBoundsInScreen()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776262"></a>

## CefOverlayController::SetSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 131 · prototype

```
void CefOverlayController::SetSize(const CefSize & size)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776263"></a>

## CefOverlayController::GetSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 137 · prototype

```
CefSize CefOverlayController::GetSize()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776264"></a>

## CefOverlayController::SetPosition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 149 · prototype

```
void CefOverlayController::SetPosition(const CefPoint & position)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776265"></a>

## CefOverlayController::GetPosition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 155 · prototype

```
CefPoint CefOverlayController::GetPosition()
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776266"></a>

## CefOverlayController::SetInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 163 · prototype

```
void CefOverlayController::SetInsets(const CefInsets & insets)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776267"></a>

## CefOverlayController::GetInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 169 · prototype

```
CefInsets CefOverlayController::GetInsets()
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776268"></a>

## CefOverlayController::SizeToPreferredSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 180 · prototype

```
void CefOverlayController::SizeToPreferredSize()
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776269"></a>

## CefOverlayController::SetVisible

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 189 · prototype

```
void CefOverlayController::SetVisible(bool visible)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776270"></a>

## CefOverlayController::IsVisible

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 198 · prototype

```
bool CefOverlayController::IsVisible()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776271"></a>

## CefOverlayController::IsDrawn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_overlay_controller.h, строка 207 · prototype

```
bool CefOverlayController::IsDrawn()
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776272"></a>

## CefPanel::CreatePanel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_panel.h, строка 61 · prototype

```
CefRefPtr<CefPanel> CefPanel::CreatePanel(CefRefPtr<CefPanelDelegate> delegate)
```

Комментарий исходника

```
--cef(optional_param=delegate)--
```

<a id="sym-1776273"></a>

## CefPanel::AsWindow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_panel.h, строка 67 · prototype

```
CefRefPtr<CefWindow> CefPanel::AsWindow()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776274"></a>

## CefPanel::SetToFillLayout

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_panel.h, строка 73 · prototype

```
CefRefPtr<CefFillLayout> CefPanel::SetToFillLayout()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776275"></a>

## CefPanel::SetToBoxLayout

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_panel.h, строка 79 · prototype

```
CefRefPtr<CefBoxLayout> CefPanel::SetToBoxLayout(const CefBoxLayoutSettings & settings)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776276"></a>

## CefPanel::GetLayout

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_panel.h, строка 86 · prototype

```
CefRefPtr<CefLayout> CefPanel::GetLayout()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776277"></a>

## CefPanel::Layout

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_panel.h, строка 93 · prototype

```
void CefPanel::Layout()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776278"></a>

## CefPanel::AddChildView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_panel.h, строка 99 · prototype

```
void CefPanel::AddChildView(CefRefPtr<CefView> view)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776279"></a>

## CefPanel::AddChildViewAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_panel.h, строка 106 · prototype

```
void CefPanel::AddChildViewAt(CefRefPtr<CefView> view,int index)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776280"></a>

## CefPanel::ReorderChildView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_panel.h, строка 113 · prototype

```
void CefPanel::ReorderChildView(CefRefPtr<CefView> view,int index)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776281"></a>

## CefPanel::RemoveChildView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_panel.h, строка 119 · prototype

```
void CefPanel::RemoveChildView(CefRefPtr<CefView> view)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776282"></a>

## CefPanel::RemoveAllChildViews

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_panel.h, строка 126 · prototype

```
void CefPanel::RemoveAllChildViews()
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776283"></a>

## CefPanel::GetChildViewCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_panel.h, строка 132 · prototype

```
size_t CefPanel::GetChildViewCount()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776284"></a>

## CefPanel::GetChildViewAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_panel.h, строка 138 · prototype

```
CefRefPtr<CefView> CefPanel::GetChildViewAt(int index)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776285"></a>

## CefScrollView::CreateScrollView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_scroll_view.h, строка 55 · prototype

```
CefRefPtr<CefScrollView> CefScrollView::CreateScrollView(CefRefPtr<CefViewDelegate> delegate)
```

Комментарий исходника

```
--cef(optional_param=delegate)--
```

<a id="sym-1776286"></a>

## CefScrollView::SetContentView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_scroll_view.h, строка 63 · prototype

```
void CefScrollView::SetContentView(CefRefPtr<CefView> view)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776287"></a>

## CefScrollView::GetContentView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_scroll_view.h, строка 69 · prototype

```
CefRefPtr<CefView> CefScrollView::GetContentView()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776288"></a>

## CefScrollView::GetVisibleContentRect

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_scroll_view.h, строка 75 · prototype

```
CefRect CefScrollView::GetVisibleContentRect()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776289"></a>

## CefScrollView::HasHorizontalScrollbar

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_scroll_view.h, строка 81 · prototype

```
bool CefScrollView::HasHorizontalScrollbar()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776290"></a>

## CefScrollView::GetHorizontalScrollbarHeight

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_scroll_view.h, строка 87 · prototype

```
int CefScrollView::GetHorizontalScrollbarHeight()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776291"></a>

## CefScrollView::HasVerticalScrollbar

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_scroll_view.h, строка 93 · prototype

```
bool CefScrollView::HasVerticalScrollbar()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776292"></a>

## CefScrollView::GetVerticalScrollbarWidth

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_scroll_view.h, строка 99 · prototype

```
int CefScrollView::GetVerticalScrollbarWidth()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776293"></a>

## CefTextfield::CreateTextfield

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 56 · prototype

```
CefRefPtr<CefTextfield> CefTextfield::CreateTextfield(CefRefPtr<CefTextfieldDelegate> delegate)
```

Комментарий исходника

```
--cef(optional_param=delegate)--
```

<a id="sym-1776294"></a>

## CefTextfield::SetPasswordInput

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 63 · prototype

```
void CefTextfield::SetPasswordInput(bool password_input)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776295"></a>

## CefTextfield::IsPasswordInput

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 69 · prototype

```
bool CefTextfield::IsPasswordInput()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776296"></a>

## CefTextfield::SetReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 75 · prototype

```
void CefTextfield::SetReadOnly(bool read_only)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776297"></a>

## CefTextfield::IsReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 81 · prototype

```
bool CefTextfield::IsReadOnly()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776298"></a>

## CefTextfield::GetText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 87 · prototype

```
CefString CefTextfield::GetText()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776299"></a>

## CefTextfield::SetText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 94 · prototype

```
void CefTextfield::SetText(const CefString & text)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776300"></a>

## CefTextfield::AppendText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 100 · prototype

```
void CefTextfield::AppendText(const CefString & text)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776301"></a>

## CefTextfield::InsertOrReplaceText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 106 · prototype

```
void CefTextfield::InsertOrReplaceText(const CefString & text)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776302"></a>

## CefTextfield::HasSelection

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 112 · prototype

```
bool CefTextfield::HasSelection()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776303"></a>

## CefTextfield::GetSelectedText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 118 · prototype

```
CefString CefTextfield::GetSelectedText()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776304"></a>

## CefTextfield::SelectAll

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 126 · prototype

```
void CefTextfield::SelectAll(bool reversed)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776305"></a>

## CefTextfield::ClearSelection

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 132 · prototype

```
void CefTextfield::ClearSelection()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776306"></a>

## CefTextfield::GetSelectedRange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 138 · prototype

```
CefRange CefTextfield::GetSelectedRange()
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776307"></a>

## CefTextfield::SelectRange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 144 · prototype

```
void CefTextfield::SelectRange(const CefRange & range)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776308"></a>

## CefTextfield::GetCursorPosition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 150 · prototype

```
size_t CefTextfield::GetCursorPosition()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776309"></a>

## CefTextfield::SetTextColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 156 · prototype

```
void CefTextfield::SetTextColor(cef_color_t color)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776310"></a>

## CefTextfield::GetTextColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 162 · prototype

```
cef_color_t CefTextfield::GetTextColor()
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776311"></a>

## CefTextfield::SetSelectionTextColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 168 · prototype

```
void CefTextfield::SetSelectionTextColor(cef_color_t color)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776312"></a>

## CefTextfield::GetSelectionTextColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 174 · prototype

```
cef_color_t CefTextfield::GetSelectionTextColor()
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776313"></a>

## CefTextfield::SetSelectionBackgroundColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 180 · prototype

```
void CefTextfield::SetSelectionBackgroundColor(cef_color_t color)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776314"></a>

## CefTextfield::GetSelectionBackgroundColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 186 · prototype

```
cef_color_t CefTextfield::GetSelectionBackgroundColor()
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776315"></a>

## CefTextfield::SetFontList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 201 · prototype

```
void CefTextfield::SetFontList(const CefString & font_list)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776316"></a>

## CefTextfield::ApplyTextColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 209 · prototype

```
void CefTextfield::ApplyTextColor(cef_color_t color,const CefRange & range)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776317"></a>

## CefTextfield::ApplyTextStyle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 218 · prototype

```
void CefTextfield::ApplyTextStyle(cef_text_style_t style,bool add,const CefRange & range)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776318"></a>

## CefTextfield::IsCommandEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 227 · prototype

```
bool CefTextfield::IsCommandEnabled(cef_text_field_commands_t command_id)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776319"></a>

## CefTextfield::ExecuteCommand

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 233 · prototype

```
void CefTextfield::ExecuteCommand(cef_text_field_commands_t command_id)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776320"></a>

## CefTextfield::ClearEditHistory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 239 · prototype

```
void CefTextfield::ClearEditHistory()
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776321"></a>

## CefTextfield::SetPlaceholderText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 246 · prototype

```
void CefTextfield::SetPlaceholderText(const CefString & text)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776322"></a>

## CefTextfield::GetPlaceholderText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 253 · prototype

```
CefString CefTextfield::GetPlaceholderText()
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776323"></a>

## CefTextfield::SetPlaceholderTextColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 259 · prototype

```
void CefTextfield::SetPlaceholderTextColor(cef_color_t color)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776324"></a>

## CefTextfield::SetAccessibleName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield.h, строка 265 · prototype

```
void CefTextfield::SetAccessibleName(const CefString & name)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776325"></a>

## CefTextfieldDelegate::OnKeyEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield_delegate.h, строка 59 · function

```
bool CefTextfieldDelegate::OnKeyEvent(CefRefPtr<CefTextfield> textfield,const CefKeyEvent & event)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–62

```
61 Возвращает false
```

<a id="sym-1776326"></a>

## CefTextfieldDelegate::OnAfterUserAction

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_textfield_delegate.h, строка 68 · function

```
void CefTextfieldDelegate::OnAfterUserAction(CefRefPtr<CefTextfield> textfield)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1776327"></a>

## CefView::AsBrowserView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 63 · prototype

```
CefRefPtr<CefBrowserView> CefView::AsBrowserView()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776328"></a>

## CefView::AsButton

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 69 · prototype

```
CefRefPtr<CefButton> CefView::AsButton()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776329"></a>

## CefView::AsPanel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 75 · prototype

```
CefRefPtr<CefPanel> CefView::AsPanel()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776330"></a>

## CefView::AsScrollView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 81 · prototype

```
CefRefPtr<CefScrollView> CefView::AsScrollView()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776331"></a>

## CefView::AsTextfield

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 87 · prototype

```
CefRefPtr<CefTextfield> CefView::AsTextfield()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776332"></a>

## CefView::GetTypeString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 94 · prototype

```
CefString CefView::GetTypeString()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776333"></a>

## CefView::ToString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 103 · prototype

```
CefString CefView::ToString(bool include_children)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776334"></a>

## CefView::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 109 · prototype

```
bool CefView::IsValid()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776335"></a>

## CefView::IsAttached

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 116 · prototype

```
bool CefView::IsAttached()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776336"></a>

## CefView::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 122 · prototype

```
bool CefView::IsSame(CefRefPtr<CefView> that)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776337"></a>

## CefView::GetDelegate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 128 · prototype

```
CefRefPtr<CefViewDelegate> CefView::GetDelegate()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776338"></a>

## CefView::GetWindow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 134 · prototype

```
CefRefPtr<CefWindow> CefView::GetWindow()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776339"></a>

## CefView::GetID

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 140 · prototype

```
int CefView::GetID()
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776340"></a>

## CefView::SetID

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 147 · prototype

```
void CefView::SetID(int id)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776341"></a>

## CefView::GetGroupID

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 153 · prototype

```
int CefView::GetGroupID()
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776342"></a>

## CefView::SetGroupID

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 161 · prototype

```
void CefView::SetGroupID(int group_id)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776343"></a>

## CefView::GetParentView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 167 · prototype

```
CefRefPtr<CefView> CefView::GetParentView()
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776344"></a>

## CefView::GetViewForID

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 175 · prototype

```
CefRefPtr<CefView> CefView::GetViewForID(int id)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776345"></a>

## CefView::SetBounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 182 · prototype

```
void CefView::SetBounds(const CefRect & bounds)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776346"></a>

## CefView::GetBounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 189 · prototype

```
CefRect CefView::GetBounds()
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776347"></a>

## CefView::GetBoundsInScreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 196 · prototype

```
CefRect CefView::GetBoundsInScreen()
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776348"></a>

## CefView::SetSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 203 · prototype

```
void CefView::SetSize(const CefSize & size)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776349"></a>

## CefView::GetSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 210 · prototype

```
CefSize CefView::GetSize()
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776350"></a>

## CefView::SetPosition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 217 · prototype

```
void CefView::SetPosition(const CefPoint & position)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776351"></a>

## CefView::GetPosition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 224 · prototype

```
CefPoint CefView::GetPosition()
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776352"></a>

## CefView::SetInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 231 · prototype

```
void CefView::SetInsets(const CefInsets & insets)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776353"></a>

## CefView::GetInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 238 · prototype

```
CefInsets CefView::GetInsets()
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776354"></a>

## CefView::GetPreferredSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 246 · prototype

```
CefSize CefView::GetPreferredSize()
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776355"></a>

## CefView::SizeToPreferredSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 253 · prototype

```
void CefView::SizeToPreferredSize()
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776356"></a>

## CefView::GetMinimumSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 260 · prototype

```
CefSize CefView::GetMinimumSize()
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776357"></a>

## CefView::GetMaximumSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 267 · prototype

```
CefSize CefView::GetMaximumSize()
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776358"></a>

## CefView::GetHeightForWidth

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 273 · prototype

```
int CefView::GetHeightForWidth(int width)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776359"></a>

## CefView::InvalidateLayout

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 281 · prototype

```
void CefView::InvalidateLayout()
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776360"></a>

## CefView::SetVisible

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 293 · prototype

```
void CefView::SetVisible(bool visible)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776361"></a>

## CefView::IsVisible

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 304 · prototype

```
bool CefView::IsVisible()
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776362"></a>

## CefView::IsDrawn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 314 · prototype

```
bool CefView::IsDrawn()
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776363"></a>

## CefView::SetEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 323 · prototype

```
void CefView::SetEnabled(bool enabled)
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776364"></a>

## CefView::IsEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 329 · prototype

```
bool CefView::IsEnabled()
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776365"></a>

## CefView::SetFocusable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 337 · prototype

```
void CefView::SetFocusable(bool focusable)
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776366"></a>

## CefView::IsFocusable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 343 · prototype

```
bool CefView::IsFocusable()
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776367"></a>

## CefView::IsAccessibilityFocusable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 350 · prototype

```
bool CefView::IsAccessibilityFocusable()
```

Явное объявление · строки 350–350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776368"></a>

## CefView::RequestFocus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 357 · prototype

```
void CefView::RequestFocus()
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776369"></a>

## CefView::SetBackgroundColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 364 · prototype

```
void CefView::SetBackgroundColor(cef_color_t color)
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776370"></a>

## CefView::GetBackgroundColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 374 · prototype

```
cef_color_t CefView::GetBackgroundColor()
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776371"></a>

## CefView::GetThemeColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 383 · prototype

```
cef_color_t CefView::GetThemeColor(int color_id)
```

Явное объявление · строки 383–383

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776372"></a>

## CefView::ConvertPointToScreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 393 · prototype

```
bool CefView::ConvertPointToScreen(CefPoint & point)
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776373"></a>

## CefView::ConvertPointFromScreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 403 · prototype

```
bool CefView::ConvertPointFromScreen(CefPoint & point)
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776374"></a>

## CefView::ConvertPointToWindow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 411 · prototype

```
bool CefView::ConvertPointToWindow(CefPoint & point)
```

Явное объявление · строки 411–411

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776375"></a>

## CefView::ConvertPointFromWindow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 419 · prototype

```
bool CefView::ConvertPointFromWindow(CefPoint & point)
```

Явное объявление · строки 419–419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776376"></a>

## CefView::ConvertPointToView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 428 · prototype

```
bool CefView::ConvertPointToView(CefRefPtr<CefView> view,CefPoint & point)
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776377"></a>

## CefView::ConvertPointFromView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view.h, строка 437 · prototype

```
bool CefView::ConvertPointFromView(CefRefPtr<CefView> view,CefPoint & point)
```

Явное объявление · строки 437–437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776378"></a>

## CefViewDelegate::GetPreferredSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view_delegate.h, строка 59 · function

```
CefSize CefViewDelegate::GetPreferredSize(CefRefPtr<CefView> view)
```

Возвращает результат CefSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–61

```
60 Возвращает CefSize()
```

<a id="sym-1776379"></a>

## CefViewDelegate::GetMinimumSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view_delegate.h, строка 67 · function

```
CefSize CefViewDelegate::GetMinimumSize(CefRefPtr<CefView> view)
```

Возвращает результат CefSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает CefSize()
```

<a id="sym-1776380"></a>

## CefViewDelegate::GetMaximumSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view_delegate.h, строка 73 · function

```
CefSize CefViewDelegate::GetMaximumSize(CefRefPtr<CefView> view)
```

Возвращает результат CefSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает CefSize()
```

<a id="sym-1776381"></a>

## CefViewDelegate::GetHeightForWidth

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view_delegate.h, строка 82 · function

```
int CefViewDelegate::GetHeightForWidth(CefRefPtr<CefView> view,int width)
```

AST · строки 82–84

```
83 Возвращает 0
```

<a id="sym-1776382"></a>

## CefViewDelegate::OnParentViewChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view_delegate.h, строка 94 · function

```
void CefViewDelegate::OnParentViewChanged(CefRefPtr<CefView> view,bool added,CefRefPtr<CefView> parent)
```

AST · строки 94–96

```
96 Пустое тело функции.
```

<a id="sym-1776383"></a>

## CefViewDelegate::OnChildViewChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view_delegate.h, строка 106 · function

```
void CefViewDelegate::OnChildViewChanged(CefRefPtr<CefView> view,bool added,CefRefPtr<CefView> child)
```

AST · строки 106–108

```
108 Пустое тело функции.
```

<a id="sym-1776384"></a>

## CefViewDelegate::OnWindowChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view_delegate.h, строка 114 · function

```
void CefViewDelegate::OnWindowChanged(CefRefPtr<CefView> view,bool added)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1776385"></a>

## CefViewDelegate::OnLayoutChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view_delegate.h, строка 120 · function

```
void CefViewDelegate::OnLayoutChanged(CefRefPtr<CefView> view,const CefRect & new_bounds)
```

AST · строки 120–121

```
121 Пустое тело функции.
```

<a id="sym-1776386"></a>

## CefViewDelegate::OnFocus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view_delegate.h, строка 127 · function

```
void CefViewDelegate::OnFocus(CefRefPtr<CefView> view)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1776387"></a>

## CefViewDelegate::OnBlur

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view_delegate.h, строка 133 · function

```
void CefViewDelegate::OnBlur(CefRefPtr<CefView> view)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1776388"></a>

## CefViewDelegate::OnThemeChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_view_delegate.h, строка 154 · function

```
void CefViewDelegate::OnThemeChanged(CefRefPtr<CefView> view)
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-1776389"></a>

## CefWindow::CreateTopLevelWindow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 64 · prototype

```
CefRefPtr<CefWindow> CefWindow::CreateTopLevelWindow(CefRefPtr<CefWindowDelegate> delegate)
```

Комментарий исходника

```
--cef(optional_param=delegate)--
```

<a id="sym-1776390"></a>

## CefWindow::Show

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 71 · prototype

```
void CefWindow::Show()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776391"></a>

## CefWindow::ShowAsBrowserModalDialog

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 84 · prototype

```
void CefWindow::ShowAsBrowserModalDialog(CefRefPtr<CefBrowserView> browser_view)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776392"></a>

## CefWindow::Hide

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 91 · prototype

```
void CefWindow::Hide()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776393"></a>

## CefWindow::CenterWindow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 97 · prototype

```
void CefWindow::CenterWindow(const CefSize & size)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776394"></a>

## CefWindow::Close

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 103 · prototype

```
void CefWindow::Close()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776395"></a>

## CefWindow::IsClosed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 109 · prototype

```
bool CefWindow::IsClosed()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776396"></a>

## CefWindow::Activate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 115 · prototype

```
void CefWindow::Activate()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776397"></a>

## CefWindow::Deactivate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 122 · prototype

```
void CefWindow::Deactivate()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776398"></a>

## CefWindow::IsActive

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 128 · prototype

```
bool CefWindow::IsActive()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776399"></a>

## CefWindow::BringToTop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 134 · prototype

```
void CefWindow::BringToTop()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776400"></a>

## CefWindow::SetAlwaysOnTop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 140 · prototype

```
void CefWindow::SetAlwaysOnTop(bool on_top)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776401"></a>

## CefWindow::IsAlwaysOnTop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 147 · prototype

```
bool CefWindow::IsAlwaysOnTop()
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776402"></a>

## CefWindow::Maximize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 153 · prototype

```
void CefWindow::Maximize()
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776403"></a>

## CefWindow::Minimize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 159 · prototype

```
void CefWindow::Minimize()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776404"></a>

## CefWindow::Restore

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 165 · prototype

```
void CefWindow::Restore()
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776405"></a>

## CefWindow::SetFullscreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 173 · prototype

```
void CefWindow::SetFullscreen(bool fullscreen)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776406"></a>

## CefWindow::IsMaximized

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 179 · prototype

```
bool CefWindow::IsMaximized()
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776407"></a>

## CefWindow::IsMinimized

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 185 · prototype

```
bool CefWindow::IsMinimized()
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776408"></a>

## CefWindow::IsFullscreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 191 · prototype

```
bool CefWindow::IsFullscreen()
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776409"></a>

## CefWindow::SetTitle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 197 · prototype

```
void CefWindow::SetTitle(const CefString & title)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776410"></a>

## CefWindow::GetTitle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 203 · prototype

```
CefString CefWindow::GetTitle()
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776411"></a>

## CefWindow::SetWindowIcon

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 210 · prototype

```
void CefWindow::SetWindowIcon(CefRefPtr<CefImage> image)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776412"></a>

## CefWindow::GetWindowIcon

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 216 · prototype

```
CefRefPtr<CefImage> CefWindow::GetWindowIcon()
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776413"></a>

## CefWindow::SetWindowAppIcon

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 225 · prototype

```
void CefWindow::SetWindowAppIcon(CefRefPtr<CefImage> image)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776414"></a>

## CefWindow::GetWindowAppIcon

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 231 · prototype

```
CefRefPtr<CefImage> CefWindow::GetWindowAppIcon()
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776415"></a>

## CefWindow::AddOverlayView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 264 · prototype

```
CefRefPtr<CefOverlayController> CefWindow::AddOverlayView(CefRefPtr<CefView> view,cef_docking_mode_t docking_mode,bool can_activate)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776416"></a>

## CefWindow::ShowMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 275 · prototype

```
void CefWindow::ShowMenu(CefRefPtr<CefMenuModel> menu_model,const CefPoint & screen_point,cef_menu_anchor_position_t anchor_position)
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776417"></a>

## CefWindow::CancelMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 283 · prototype

```
void CefWindow::CancelMenu()
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776418"></a>

## CefWindow::GetDisplay

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 290 · prototype

```
CefRefPtr<CefDisplay> CefWindow::GetDisplay()
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776419"></a>

## CefWindow::GetClientAreaBoundsInScreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 297 · prototype

```
CefRect CefWindow::GetClientAreaBoundsInScreen()
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776420"></a>

## CefWindow::SetDraggableRegions

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 306 · prototype

```
void CefWindow::SetDraggableRegions(const std::vector<CefDraggableRegion> & regions)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776421"></a>

## CefWindow::GetWindowHandle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 313 · prototype

```
CefWindowHandle CefWindow::GetWindowHandle()
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776422"></a>

## CefWindow::SendKeyPress

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 323 · prototype

```
void CefWindow::SendKeyPress(int key_code,uint32_t event_flags)
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776423"></a>

## CefWindow::SendMouseMove

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 331 · prototype

```
void CefWindow::SendMouseMove(int screen_x,int screen_y)
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776424"></a>

## CefWindow::SendMouseEvents

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 343 · prototype

```
void CefWindow::SendMouseEvents(cef_mouse_button_type_t button,bool mouse_down,bool mouse_up)
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776425"></a>

## CefWindow::SetAccelerator

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 362 · prototype

```
void CefWindow::SetAccelerator(int command_id,int key_code,bool shift_pressed,bool ctrl_pressed,bool alt_pressed,bool high_priority)
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776426"></a>

## CefWindow::RemoveAccelerator

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 373 · prototype

```
void CefWindow::RemoveAccelerator(int command_id)
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776427"></a>

## CefWindow::RemoveAllAccelerators

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 379 · prototype

```
void CefWindow::RemoveAllAccelerators()
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776428"></a>

## CefWindow::SetThemeColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 404 · prototype

```
void CefWindow::SetThemeColor(int color_id,cef_color_t color)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776429"></a>

## CefWindow::ThemeChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 416 · prototype

```
void CefWindow::ThemeChanged()
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776430"></a>

## CefWindow::GetRuntimeStyle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window.h, строка 423 · prototype

```
cef_runtime_style_t CefWindow::GetRuntimeStyle()
```

Явное объявление · строки 423–423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776431"></a>

## CefWindowDelegate::OnWindowCreated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 56 · function

```
void CefWindowDelegate::OnWindowCreated(CefRefPtr<CefWindow> window)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1776432"></a>

## CefWindowDelegate::OnWindowClosing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 62 · function

```
void CefWindowDelegate::OnWindowClosing(CefRefPtr<CefWindow> window)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1776433"></a>

## CefWindowDelegate::OnWindowDestroyed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 70 · function

```
void CefWindowDelegate::OnWindowDestroyed(CefRefPtr<CefWindow> window)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1776434"></a>

## CefWindowDelegate::OnWindowActivationChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 76 · function

```
void CefWindowDelegate::OnWindowActivationChanged(CefRefPtr<CefWindow> window,bool active)
```

AST · строки 76–77

```
77 Пустое тело функции.
```

<a id="sym-1776435"></a>

## CefWindowDelegate::OnWindowBoundsChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 84 · function

```
void CefWindowDelegate::OnWindowBoundsChanged(CefRefPtr<CefWindow> window,const CefRect & new_bounds)
```

AST · строки 84–85

```
85 Пустое тело функции.
```

<a id="sym-1776436"></a>

## CefWindowDelegate::OnWindowFullscreenTransition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 97 · function

```
void CefWindowDelegate::OnWindowFullscreenTransition(CefRefPtr<CefWindow> window,bool is_completed)
```

AST · строки 97–98

```
98 Пустое тело функции.
```

<a id="sym-1776437"></a>

## CefWindowDelegate::GetParentWindow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 109 · function

```
CefRefPtr<CefWindow> CefWindowDelegate::GetParentWindow(CefRefPtr<CefWindow> window,bool * is_menu,bool * can_activate_menu)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 109–113

```
112 Возвращает nullptr
```

<a id="sym-1776438"></a>

## CefWindowDelegate::IsWindowModalDialog

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 124 · function

```
bool CefWindowDelegate::IsWindowModalDialog(CefRefPtr<CefWindow> window)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–126

```
125 Возвращает false
```

<a id="sym-1776439"></a>

## CefWindowDelegate::GetInitialBounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 137 · function

```
CefRect CefWindowDelegate::GetInitialBounds(CefRefPtr<CefWindow> window)
```

Возвращает результат CefRect без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–139

```
138 Возвращает CefRect()
```

<a id="sym-1776440"></a>

## CefWindowDelegate::GetInitialShowState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 145 · function

```
cef_show_state_t CefWindowDelegate::GetInitialShowState(CefRefPtr<CefWindow> window)
```

AST · строки 145–147

```
146 Возвращает CEF_SHOW_STATE_NORMAL
```

<a id="sym-1776441"></a>

## CefWindowDelegate::IsFrameless

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 155 · function

```
bool CefWindowDelegate::IsFrameless(CefRefPtr<CefWindow> window)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 155–155

```
155 Возвращает false
```

<a id="sym-1776442"></a>

## CefWindowDelegate::WithStandardWindowButtons

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 162 · function

```
bool CefWindowDelegate::WithStandardWindowButtons(CefRefPtr<CefWindow> window)
```

AST · строки 162–164

```
163 Возвращает !IsFrameless(window)
```

<a id="sym-1776443"></a>

## CefWindowDelegate::GetTitlebarHeight

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 174 · function

```
bool CefWindowDelegate::GetTitlebarHeight(CefRefPtr<CefWindow> window,float * titlebar_height)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 174–177

```
176 Возвращает false
```

<a id="sym-1776444"></a>

## CefWindowDelegate::AcceptsFirstMouse

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 190 · function

```
cef_state_t CefWindowDelegate::AcceptsFirstMouse(CefRefPtr<CefWindow> window)
```

AST · строки 190–192

```
191 Возвращает STATE_DEFAULT
```

<a id="sym-1776445"></a>

## CefWindowDelegate::CanResize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 198 · function

```
bool CefWindowDelegate::CanResize(CefRefPtr<CefWindow> window)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 198–198

```
198 Возвращает true
```

<a id="sym-1776446"></a>

## CefWindowDelegate::CanMaximize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 204 · function

```
bool CefWindowDelegate::CanMaximize(CefRefPtr<CefWindow> window)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 204–204

```
204 Возвращает true
```

<a id="sym-1776447"></a>

## CefWindowDelegate::CanMinimize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 210 · function

```
bool CefWindowDelegate::CanMinimize(CefRefPtr<CefWindow> window)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 210–210

```
210 Возвращает true
```

<a id="sym-1776448"></a>

## CefWindowDelegate::CanClose

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 217 · function

```
bool CefWindowDelegate::CanClose(CefRefPtr<CefWindow> window)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 217–217

```
217 Возвращает true
```

<a id="sym-1776449"></a>

## CefWindowDelegate::OnAccelerator

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 225 · function

```
bool CefWindowDelegate::OnAccelerator(CefRefPtr<CefWindow> window,int command_id)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 225–227

```
226 Возвращает false
```

<a id="sym-1776450"></a>

## CefWindowDelegate::OnKeyEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 235 · function

```
bool CefWindowDelegate::OnKeyEvent(CefRefPtr<CefWindow> window,const CefKeyEvent & event)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 235–238

```
237 Возвращает false
```

<a id="sym-1776451"></a>

## CefWindowDelegate::OnThemeColorsChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 270 · function

```
void CefWindowDelegate::OnThemeColorsChanged(CefRefPtr<CefWindow> window,bool chrome_theme)
```

AST · строки 270–271

```
271 Пустое тело функции.
```

<a id="sym-1776452"></a>

## CefWindowDelegate::GetWindowRuntimeStyle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 278 · function

```
cef_runtime_style_t CefWindowDelegate::GetWindowRuntimeStyle()
```

AST · строки 278–280

```
279 Возвращает CEF_RUNTIME_STYLE_DEFAULT
```

<a id="sym-1776453"></a>

## CefWindowDelegate::GetLinuxWindowProperties

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/views/cef_window_delegate.h, строка 287 · function

```
bool CefWindowDelegate::GetLinuxWindowProperties(CefRefPtr<CefWindow> window,CefLinuxWindowProperties & properties)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 287–290

```
289 Возвращает false
```

<a id="sym-1776454"></a>

## CefByteReadHandler::CefByteReadHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_byte_read_handler.h, строка 55 · prototype

```
CefByteReadHandler::CefByteReadHandler(const unsigned char * bytes,size_t size,CefRefPtr<CefBaseRefCounted> source)
```

Комментарий исходника

```

Create a new object for reading an array of bytes. An optional |source|
reference can be kept to keep the underlying data source from being
released while the reader exists.
```

<a id="sym-1776455"></a>

## CefByteReadHandler::CefByteReadHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_byte_read_handler.h, строка 59 · prototype

```
CefByteReadHandler::CefByteReadHandler(const CefByteReadHandler &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776456"></a>

## CefByteReadHandler::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_byte_read_handler.h, строка 60 · prototype

```
CefByteReadHandler & CefByteReadHandler::operator =(const CefByteReadHandler &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776457"></a>

## CefByteReadHandler::Read

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_byte_read_handler.h, строка 63 · prototype

```
size_t CefByteReadHandler::Read(void * ptr,size_t size,size_t n)
```

Комментарий исходника

```
CefReadHandler methods.
```

<a id="sym-1776458"></a>

## CefByteReadHandler::Seek

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_byte_read_handler.h, строка 64 · prototype

```
int CefByteReadHandler::Seek(int64_t offset,int whence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776459"></a>

## CefByteReadHandler::Tell

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_byte_read_handler.h, строка 65 · prototype

```
int64_t CefByteReadHandler::Tell()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776460"></a>

## CefByteReadHandler::Eof

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_byte_read_handler.h, строка 66 · prototype

```
int CefByteReadHandler::Eof()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776461"></a>

## CefByteReadHandler::MayBlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_byte_read_handler.h, строка 67 · function

```
bool CefByteReadHandler::MayBlock()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-1776462"></a>

## CefByteReadHandler::IMPLEMENT_REFCOUNTING

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_byte_read_handler.h, строка 77 · prototype

```
CefByteReadHandler::IMPLEMENT_REFCOUNTING(CefByteReadHandler)
```

[Одноимённые определения макроса](macros.md#macro-662)

<a id="sym-1776463"></a>

## CefCreateClosureTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_closure_task.h, строка 97 · prototype

```
CefRefPtr<CefTask> CefCreateClosureTask(base::OnceClosure closure)
```

Комментарий исходника

```

Create a CefTask that wraps a base::[Once|Repeating]Closure. Can be used in
combination with CefTaskRunner.
```

<a id="sym-1776464"></a>

## CefCreateClosureTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_closure_task.h, строка 98 · prototype

```
CefRefPtr<CefTask> CefCreateClosureTask(const base::RepeatingClosure & closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776465"></a>

## CefPostTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_closure_task.h, строка 103 · prototype

```
bool CefPostTask(CefThreadId threadId,base::OnceClosure closure)
```

Комментарий исходника

```

Post a base::[Once|Repeating]Closure for execution on the specified thread.
```

<a id="sym-1776466"></a>

## CefPostTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_closure_task.h, строка 104 · prototype

```
bool CefPostTask(CefThreadId threadId,const base::RepeatingClosure & closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776467"></a>

## CefPostDelayedTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_closure_task.h, строка 110 · prototype

```
bool CefPostDelayedTask(CefThreadId threadId,base::OnceClosure closure,int64_t delay_ms)
```

Комментарий исходника

```

Post a base::[Once|Repeating]Closure for delayed execution on the specified
thread.
```

<a id="sym-1776468"></a>

## CefPostDelayedTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_closure_task.h, строка 113 · prototype

```
bool CefPostDelayedTask(CefThreadId threadId,const base::RepeatingClosure & closure,int64_t delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776469"></a>

## CefDeleteOnThread::Destruct

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_helpers.h, строка 84 · function

```
void CefDeleteOnThread::Destruct(const T * x)
```

AST · строки 84–92

```
85 Если (CefCurrentlyOn(thread))
86   Операция — delete x
87 Иначе
88   Вызывает CefPostTask(thread, base::BindOnce(&CefDeleteOnThread<thread>::Destruct<T>, base::Unretained(x)))
```

<a id="sym-1776470"></a>

## CefScopedArgArray::CefScopedArgArray

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_helpers.h, строка 139 · function

```
CefScopedArgArray::CefScopedArgArray(int argc,char * argv[])
```

AST с фрагментами · строки 139–148

```
141 Записывает в array_ значение new char
142 Вызывает values_.resize(argc)
143 Цикл — for (int i = 0; i < argc; ++i)
144   Записывает в values_[i] значение argv[i]
145   Записывает в array_[i] значение const_cast<char*>(values_[i].c_str())
147 Записывает в array_[argc] значение nullptr
```

<a id="sym-1776471"></a>

## CefScopedArgArray::CefScopedArgArray

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_helpers.h, строка 150 · prototype

```
CefScopedArgArray::CefScopedArgArray(const CefScopedArgArray &)
```

Явное объявление · строки 150–150

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776472"></a>

## CefScopedArgArray::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_helpers.h, строка 151 · prototype

```
CefScopedArgArray & CefScopedArgArray::operator =(const CefScopedArgArray &)
```

Явное объявление · строки 151–151

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776473"></a>

## CefScopedArgArray::~CefScopedArgArray

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_helpers.h, строка 153 · function

```
CefScopedArgArray::~CefScopedArgArray()
```

AST · строки 153–153

```
153 Операция — delete[] array_
```

<a id="sym-1776474"></a>

## CefScopedArgArray::array

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_helpers.h, строка 155 · function

```
char ** CefScopedArgArray::array() const
```

AST · строки 155–155

```
155 Возвращает array_
```

<a id="sym-1776475"></a>

## CefMessageRouterConfig::CefMessageRouterConfig

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 201 · prototype

```
CefMessageRouterConfig::CefMessageRouterConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776476"></a>

## CefBinaryBuffer::GetData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 239 · prototype

```
const void * CefBinaryBuffer::GetData() const
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776477"></a>

## CefBinaryBuffer::GetData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 246 · prototype

```
void * CefBinaryBuffer::GetData()
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776478"></a>

## CefBinaryBuffer::GetSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 251 · prototype

```
size_t CefBinaryBuffer::GetSize() const
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776479"></a>

## CefMessageRouterBrowserSide::Callback::Success

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 275 · prototype

```
void CefMessageRouterBrowserSide::Callback::Success(const CefString & response)
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776480"></a>

## CefMessageRouterBrowserSide::Callback::Success

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 282 · prototype

```
void CefMessageRouterBrowserSide::Callback::Success(const void * data,size_t size)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776481"></a>

## CefMessageRouterBrowserSide::Callback::Failure

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 288 · prototype

```
void CefMessageRouterBrowserSide::Callback::Failure(int error_code,const CefString & error_message)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776482"></a>

## CefMessageRouterBrowserSide::Handler::OnQuery

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 309 · function

```
bool CefMessageRouterBrowserSide::Handler::OnQuery(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,int64_t query_id,const CefString & request,bool persistent,CefRefPtr<Callback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 309–316

```
315 Возвращает false
```

<a id="sym-1776483"></a>

## CefMessageRouterBrowserSide::Handler::OnQuery

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 328 · function

```
bool CefMessageRouterBrowserSide::Handler::OnQuery(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,int64_t query_id,CefRefPtr<const CefBinaryBuffer> request,bool persistent,CefRefPtr<Callback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 328–335

```
334 Возвращает false
```

<a id="sym-1776484"></a>

## CefMessageRouterBrowserSide::Handler::OnQueryCanceled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 346 · function

```
void CefMessageRouterBrowserSide::Handler::OnQueryCanceled(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,int64_t query_id)
```

AST · строки 346–348

```
348 Пустое тело функции.
```

<a id="sym-1776485"></a>

## CefMessageRouterBrowserSide::Handler::~Handler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 350 · prototype

```
CefMessageRouterBrowserSide::Handler::~Handler()
```

Явное объявление · строки 350–350

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776486"></a>

## CefMessageRouterBrowserSide::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 356 · prototype

```
CefRefPtr<CefMessageRouterBrowserSide> CefMessageRouterBrowserSide::Create(const CefMessageRouterConfig & config)
```

Комментарий исходника

```

Create a new router with the specified configuration.
```

<a id="sym-1776487"></a>

## CefMessageRouterBrowserSide::AddHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 366 · prototype

```
bool CefMessageRouterBrowserSide::AddHandler(Handler * handler,bool first)
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776488"></a>

## CefMessageRouterBrowserSide::RemoveHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 376 · prototype

```
bool CefMessageRouterBrowserSide::RemoveHandler(Handler * handler)
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776489"></a>

## CefMessageRouterBrowserSide::CancelPending

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 385 · prototype

```
void CefMessageRouterBrowserSide::CancelPending(CefRefPtr<CefBrowser> browser,Handler * handler)
```

Явное объявление · строки 385–385

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776490"></a>

## CefMessageRouterBrowserSide::GetPendingCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 393 · prototype

```
int CefMessageRouterBrowserSide::GetPendingCount(CefRefPtr<CefBrowser> browser,Handler * handler)
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776491"></a>

## CefMessageRouterBrowserSide::OnBeforeClose

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 405 · prototype

```
void CefMessageRouterBrowserSide::OnBeforeClose(CefRefPtr<CefBrowser> browser)
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776492"></a>

## CefMessageRouterBrowserSide::OnRenderProcessTerminated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 413 · prototype

```
void CefMessageRouterBrowserSide::OnRenderProcessTerminated(CefRefPtr<CefBrowser> browser)
```

Явное объявление · строки 413–413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776493"></a>

## CefMessageRouterBrowserSide::OnBeforeBrowse

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 422 · prototype

```
void CefMessageRouterBrowserSide::OnBeforeBrowse(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame)
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776494"></a>

## CefMessageRouterBrowserSide::OnProcessMessageReceived

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 429 · prototype

```
bool CefMessageRouterBrowserSide::OnProcessMessageReceived(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefProcessId source_process,CefRefPtr<CefProcessMessage> message)
```

Явное объявление · строки 429–429

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776495"></a>

## CefMessageRouterBrowserSide::~CefMessageRouterBrowserSide

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 438 · prototype

```
CefMessageRouterBrowserSide::~CefMessageRouterBrowserSide()
```

Явное объявление · строки 438–438

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776496"></a>

## CefMessageRouterRendererSide::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 451 · prototype

```
CefRefPtr<CefMessageRouterRendererSide> CefMessageRouterRendererSide::Create(const CefMessageRouterConfig & config)
```

Комментарий исходника

```

Create a new router with the specified configuration.
```

<a id="sym-1776497"></a>

## CefMessageRouterRendererSide::GetPendingCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 458 · prototype

```
int CefMessageRouterRendererSide::GetPendingCount(CefRefPtr<CefBrowser> browser,CefRefPtr<CefV8Context> context)
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776498"></a>

## CefMessageRouterRendererSide::OnContextCreated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 468 · prototype

```
void CefMessageRouterRendererSide::OnContextCreated(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefV8Context> context)
```

Явное объявление · строки 468–468

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776499"></a>

## CefMessageRouterRendererSide::OnContextReleased

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 477 · prototype

```
void CefMessageRouterRendererSide::OnContextReleased(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefV8Context> context)
```

Явное объявление · строки 477–477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776500"></a>

## CefMessageRouterRendererSide::OnProcessMessageReceived

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 485 · prototype

```
bool CefMessageRouterRendererSide::OnProcessMessageReceived(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefProcessId source_process,CefRefPtr<CefProcessMessage> message)
```

Явное объявление · строки 485–485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776501"></a>

## CefMessageRouterRendererSide::~CefMessageRouterRendererSide

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_message_router.h, строка 494 · prototype

```
CefMessageRouterRendererSide::~CefMessageRouterRendererSide()
```

Явное объявление · строки 494–494

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776502"></a>

## CefResourceManager::Request::Request

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 104 · prototype

```
CefResourceManager::Request::Request(const Request &)
```

Явное объявление · строки 104–104

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776503"></a>

## CefResourceManager::Request::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 105 · prototype

```
Request & CefResourceManager::Request::operator =(const Request &)
```

Явное объявление · строки 105–105

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776504"></a>

## CefResourceManager::Request::url

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 112 · function

```
std::string CefResourceManager::Request::url() const
```

AST · строки 112–112

```
112 Возвращает params_.url_
```

<a id="sym-1776505"></a>

## CefResourceManager::Request::browser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 117 · function

```
CefRefPtr<CefBrowser> CefResourceManager::Request::browser() const
```

AST · строки 117–117

```
117 Возвращает params_.browser_
```

<a id="sym-1776506"></a>

## CefResourceManager::Request::frame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 122 · function

```
CefRefPtr<CefFrame> CefResourceManager::Request::frame() const
```

AST · строки 122–122

```
122 Возвращает params_.frame_
```

<a id="sym-1776507"></a>

## CefResourceManager::Request::request

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 127 · function

```
CefRefPtr<CefRequest> CefResourceManager::Request::request() const
```

AST · строки 127–127

```
127 Возвращает params_.request_
```

<a id="sym-1776508"></a>

## CefResourceManager::Request::url_filter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 132 · function

```
const CefResourceManager::UrlFilter & CefResourceManager::Request::url_filter() const
```

Границы Ctags · строки 132–134

```
133 Возвращает params_.url_filter_
```

<a id="sym-1776509"></a>

## CefResourceManager::Request::mime_type_resolver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 139 · function

```
const CefResourceManager::MimeTypeResolver & CefResourceManager::Request::mime_type_resolver() const
```

Границы Ctags · строки 139–141

```
140 Возвращает params_.mime_type_resolver_
```

<a id="sym-1776510"></a>

## CefResourceManager::Request::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 151 · prototype

```
void CefResourceManager::Request::Continue(CefRefPtr<CefResourceHandler> handler)
```

Комментарий исходника

```

Continue handling the request. If |handler| is non-NULL then no
additional providers will be called and the |handler| value will be
returned via CefResourceManager::GetResourceHandler. If |handler| is
NULL then the next provider in order, if any, will be called. If there
are no additional providers then NULL will be returned via
CefResourceManager:: GetResourceHandler.
```

<a id="sym-1776511"></a>

## CefResourceManager::Request::Stop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 157 · prototype

```
void CefResourceManager::Request::Stop()
```

Комментарий исходника

```

Stop handling the request. No additional providers will be called and
NULL will be returned via CefResourceManager::GetResourceHandler.
```

<a id="sym-1776512"></a>

## CefResourceManager::Request::Request

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 167 · prototype

```
CefResourceManager::Request::Request(std::unique_ptr<RequestState> state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776513"></a>

## CefResourceManager::Request::SendRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 169 · prototype

```
std::unique_ptr<RequestState> CefResourceManager::Request::SendRequest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776514"></a>

## CefResourceManager::Request::HasState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 170 · prototype

```
bool CefResourceManager::Request::HasState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776515"></a>

## CefResourceManager::Request::ContinueOnIOThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 172 · prototype

```
void CefResourceManager::Request::ContinueOnIOThread(std::unique_ptr<RequestState> state,CefRefPtr<CefResourceHandler> handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776516"></a>

## CefResourceManager::Request::StopOnIOThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 174 · prototype

```
void CefResourceManager::Request::StopOnIOThread(std::unique_ptr<RequestState> state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776517"></a>

## CefResourceManager::Provider::OnRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 200 · prototype

```
bool CefResourceManager::Provider::OnRequest(scoped_refptr<Request> request)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776518"></a>

## CefResourceManager::Provider::OnRequestCanceled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 207 · function

```
void CefResourceManager::Provider::OnRequestCanceled(scoped_refptr<Request> request)
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-1776519"></a>

## CefResourceManager::Provider::~Provider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 209 · prototype

```
CefResourceManager::Provider::~Provider()
```

Явное объявление · строки 209–209

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776520"></a>

## CefResourceManager::CefResourceManager

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 212 · prototype

```
CefResourceManager::CefResourceManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776521"></a>

## CefResourceManager::CefResourceManager

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 214 · prototype

```
CefResourceManager::CefResourceManager(const CefResourceManager &)
```

Явное объявление · строки 214–214

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776522"></a>

## CefResourceManager::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 215 · prototype

```
CefResourceManager & CefResourceManager::operator =(const CefResourceManager &)
```

Явное объявление · строки 215–215

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776523"></a>

## CefResourceManager::AddContentProvider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 223 · prototype

```
void CefResourceManager::AddContentProvider(const std::string & url,const std::string & content,const std::string & mime_type,int order,const std::string & identifier)
```

Комментарий исходника

```

Add a provider that maps requests for |url| to |content|. |url| should be
fully qualified but not include a query or fragment component. If
|mime_type| is empty the MimeTypeResolver will be used. See comments on
AddProvider for usage of the |order| and |identifier| parameters.
```

<a id="sym-1776524"></a>

## CefResourceManager::AddDirectoryProvider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 236 · prototype

```
void CefResourceManager::AddDirectoryProvider(const std::string & url_path,const std::string & directory_path,int order,const std::string & identifier)
```

Комментарий исходника

```

Add a provider that maps requests that start with |url_path| to files
under |directory_path|. |url_path| should include an origin and optional
path component only. Files will be loaded when a matching URL is
requested. See comments on AddProvider for usage of the |order| and
|identifier| parameters.
```

<a id="sym-1776525"></a>

## CefResourceManager::AddArchiveProvider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 248 · prototype

```
void CefResourceManager::AddArchiveProvider(const std::string & url_path,const std::string & archive_path,const std::string & password,int order,const std::string & identifier)
```

Комментарий исходника

```

Add a provider that maps requests that start with |url_path| to files
stored in the archive file at |archive_path|. |url_path| should include an
origin and optional path component only. The archive file will be loaded
when a matching URL is requested for the first time. See comments on
AddProvider for usage of the |order| and |identifier| parameters.
```

<a id="sym-1776526"></a>

## CefResourceManager::AddProvider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 261 · prototype

```
void CefResourceManager::AddProvider(Provider * provider,int order,const std::string & identifier)
```

Комментарий исходника

```

Add a provider. This object takes ownership of |provider|. Providers will
be called in ascending order based on the |order| value. Multiple
providers sharing the same |order| value will be called in the order that
they were added. The |identifier| value, which does not need to be unique,
can be used to remove the provider at a later time.
```

<a id="sym-1776527"></a>

## CefResourceManager::RemoveProviders

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 271 · prototype

```
void CefResourceManager::RemoveProviders(const std::string & identifier)
```

Комментарий исходника

```

Remove all providers with the specified |identifier| value. If any removed
providers have pending requests the Provider::OnRequestCancel method will
be called. The removed providers may be deleted immediately or at a later
time.
```

<a id="sym-1776528"></a>

## CefResourceManager::RemoveAllProviders

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 278 · prototype

```
void CefResourceManager::RemoveAllProviders()
```

Комментарий исходника

```

Remove all providers. If any removed providers have pending requests the
Provider::OnRequestCancel method will be called. The removed providers may
be deleted immediately or at a later time.
```

<a id="sym-1776529"></a>

## CefResourceManager::SetUrlFilter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 284 · prototype

```
void CefResourceManager::SetUrlFilter(const UrlFilter & filter)
```

Комментарий исходника

```

Set the url filter. If not set the default no-op filter will be used.
Changes to this value will not affect currently pending requests.
```

<a id="sym-1776530"></a>

## CefResourceManager::SetMimeTypeResolver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 290 · prototype

```
void CefResourceManager::SetMimeTypeResolver(const MimeTypeResolver & resolver)
```

Комментарий исходника

```

Set the mime type resolver. If not set the default resolver will be used.
Changes to this value will not affect currently pending requests.
```

<a id="sym-1776531"></a>

## CefResourceManager::OnBeforeResourceLoad

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 299 · prototype

```
cef_return_value_t CefResourceManager::OnBeforeResourceLoad(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,CefRefPtr<CefCallback> callback)
```

Комментарий исходника

```

Called from CefRequestHandler::OnBeforeResourceLoad on the browser process
IO thread.
```

<a id="sym-1776532"></a>

## CefResourceManager::GetResourceHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 308 · prototype

```
CefRefPtr<CefResourceHandler> CefResourceManager::GetResourceHandler(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request)
```

Комментарий исходника

```

Called from CefRequestHandler::GetResourceHandler on the browser process
IO thread.
```

<a id="sym-1776533"></a>

## CefResourceManager::~CefResourceManager

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 319 · prototype

```
CefResourceManager::~CefResourceManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776534"></a>

## CefResourceManager::RequestState::~RequestState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 328 · prototype

```
CefResourceManager::RequestState::~RequestState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776535"></a>

## CefResourceManager::SendRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 349 · prototype

```
bool CefResourceManager::SendRequest(std::unique_ptr<RequestState> state)
```

Комментарий исходника

```
Methods that manage request state between requests. Called on the browser
process IO thread.
```

<a id="sym-1776536"></a>

## CefResourceManager::ContinueRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 350 · prototype

```
void CefResourceManager::ContinueRequest(std::unique_ptr<RequestState> state,CefRefPtr<CefResourceHandler> handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776537"></a>

## CefResourceManager::StopRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 352 · prototype

```
void CefResourceManager::StopRequest(std::unique_ptr<RequestState> state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776538"></a>

## CefResourceManager::IncrementProvider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 353 · prototype

```
bool CefResourceManager::IncrementProvider(RequestState * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776539"></a>

## CefResourceManager::DetachRequestFromProvider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 354 · prototype

```
void CefResourceManager::DetachRequestFromProvider(RequestState * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776540"></a>

## CefResourceManager::GetNextValidProvider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 355 · prototype

```
void CefResourceManager::GetNextValidProvider(ProviderEntryList::iterator & iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776541"></a>

## CefResourceManager::DeleteProvider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_resource_manager.h, строка 356 · prototype

```
void CefResourceManager::DeleteProvider(ProviderEntryList::iterator & iterator,bool stop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776542"></a>

## CefScopedTempDir::CefScopedTempDir

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_scoped_temp_dir.h, строка 60 · prototype

```
CefScopedTempDir::CefScopedTempDir()
```

Комментарий исходника

```

No directory is owned/created initially.
```

<a id="sym-1776543"></a>

## CefScopedTempDir::CefScopedTempDir

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_scoped_temp_dir.h, строка 62 · prototype

```
CefScopedTempDir::CefScopedTempDir(const CefScopedTempDir &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776544"></a>

## CefScopedTempDir::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_scoped_temp_dir.h, строка 63 · prototype

```
CefScopedTempDir & CefScopedTempDir::operator =(const CefScopedTempDir &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776545"></a>

## CefScopedTempDir::~CefScopedTempDir

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_scoped_temp_dir.h, строка 68 · prototype

```
CefScopedTempDir::~CefScopedTempDir()
```

Комментарий исходника

```

Recursively delete path.
```

<a id="sym-1776546"></a>

## CefScopedTempDir::CreateUniqueTempDir

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_scoped_temp_dir.h, строка 74 · prototype

```
bool CefScopedTempDir::CreateUniqueTempDir()
```

Комментарий исходника

```

Creates a unique directory in TempPath, and takes ownership of it.
See file_util::CreateNewTemporaryDirectory.
```

<a id="sym-1776547"></a>

## CefScopedTempDir::CreateUniqueTempDirUnderPath

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_scoped_temp_dir.h, строка 79 · prototype

```
bool CefScopedTempDir::CreateUniqueTempDirUnderPath(const CefString & path)
```

Комментарий исходника

```

Creates a unique directory under a given path, and takes ownership of it.
```

<a id="sym-1776548"></a>

## CefScopedTempDir::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_scoped_temp_dir.h, строка 85 · prototype

```
bool CefScopedTempDir::Set(const CefString & path)
```

Комментарий исходника

```

Takes ownership of directory at |path|, creating it if necessary.
Don't call multiple times unless Take() has been called first.
```

<a id="sym-1776549"></a>

## CefScopedTempDir::Delete

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_scoped_temp_dir.h, строка 90 · prototype

```
bool CefScopedTempDir::Delete()
```

Комментарий исходника

```

Deletes the temporary directory wrapped by this object.
```

<a id="sym-1776550"></a>

## CefScopedTempDir::Take

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_scoped_temp_dir.h, строка 96 · prototype

```
CefString CefScopedTempDir::Take()
```

Комментарий исходника

```

Caller takes ownership of the temporary directory so it won't be destroyed
when this object goes out of scope.
```

<a id="sym-1776551"></a>

## CefScopedTempDir::GetPath

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_scoped_temp_dir.h, строка 102 · prototype

```
const CefString & CefScopedTempDir::GetPath() const
```

Комментарий исходника

```

Returns the path to the created directory. Call one of the
CreateUniqueTempDir* methods before getting the path.
```

<a id="sym-1776552"></a>

## CefScopedTempDir::IsEmpty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_scoped_temp_dir.h, строка 107 · prototype

```
bool CefScopedTempDir::IsEmpty() const
```

Комментарий исходника

```

Returns true if path_ is empty.
```

<a id="sym-1776553"></a>

## CefScopedTempDir::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_scoped_temp_dir.h, строка 112 · prototype

```
bool CefScopedTempDir::IsValid() const
```

Комментарий исходника

```

Returns true if path_ is non-empty and exists.
```

<a id="sym-1776554"></a>

## CefStreamResourceHandler::CefStreamResourceHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_stream_resource_handler.h, строка 52 · prototype

```
CefStreamResourceHandler::CefStreamResourceHandler(const CefString & mime_type,CefRefPtr<CefStreamReader> stream)
```

Комментарий исходника

```

Create a new object with default response values.
```

<a id="sym-1776555"></a>

## CefStreamResourceHandler::CefStreamResourceHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_stream_resource_handler.h, строка 57 · prototype

```
CefStreamResourceHandler::CefStreamResourceHandler(int status_code,const CefString & status_text,const CefString & mime_type,CefResponse::HeaderMap header_map,CefRefPtr<CefStreamReader> stream)
```

Комментарий исходника

```

Create a new object with explicit response values.
```

<a id="sym-1776556"></a>

## CefStreamResourceHandler::CefStreamResourceHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_stream_resource_handler.h, строка 63 · prototype

```
CefStreamResourceHandler::CefStreamResourceHandler(const CefStreamResourceHandler &)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776557"></a>

## CefStreamResourceHandler::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_stream_resource_handler.h, строка 64 · prototype

```
CefStreamResourceHandler & CefStreamResourceHandler::operator =(const CefStreamResourceHandler &)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776558"></a>

## CefStreamResourceHandler::Open

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_stream_resource_handler.h, строка 67 · prototype

```
bool CefStreamResourceHandler::Open(CefRefPtr<CefRequest> request,bool & handle_request,CefRefPtr<CefCallback> callback)
```

Комментарий исходника

```
CefResourceHandler methods.
```

<a id="sym-1776559"></a>

## CefStreamResourceHandler::GetResponseHeaders

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_stream_resource_handler.h, строка 70 · prototype

```
void CefStreamResourceHandler::GetResponseHeaders(CefRefPtr<CefResponse> response,int64_t & response_length,CefString & redirectUrl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776560"></a>

## CefStreamResourceHandler::Read

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_stream_resource_handler.h, строка 73 · prototype

```
bool CefStreamResourceHandler::Read(void * data_out,int bytes_to_read,int & bytes_read,CefRefPtr<CefResourceReadCallback> callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776561"></a>

## CefStreamResourceHandler::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_stream_resource_handler.h, строка 77 · prototype

```
void CefStreamResourceHandler::Cancel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776562"></a>

## CefStreamResourceHandler::IMPLEMENT_REFCOUNTING

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_stream_resource_handler.h, строка 86 · prototype

```
CefStreamResourceHandler::IMPLEMENT_REFCOUNTING(CefStreamResourceHandler)
```

[Одноимённые определения макроса](macros.md#macro-662)

<a id="sym-1776563"></a>

## CefXmlObject::CefXmlObject

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 80 · prototype

```
CefXmlObject::CefXmlObject(const CefString & name)
```

Комментарий исходника

```

Create a new object with the specified name. An object name must always be
at least one character long.
```

<a id="sym-1776564"></a>

## CefXmlObject::CefXmlObject

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 82 · prototype

```
CefXmlObject::CefXmlObject(const CefXmlObject &)
```

Явное объявление · строки 82–82

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776565"></a>

## CefXmlObject::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 83 · prototype

```
CefXmlObject & CefXmlObject::operator =(const CefXmlObject &)
```

Явное объявление · строки 83–83

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776566"></a>

## CefXmlObject::Load

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 89 · prototype

```
bool CefXmlObject::Load(CefRefPtr<CefStreamReader> stream,CefXmlReader::EncodingType encodingType,const CefString & URI,CefString * loadError)
```

Комментарий исходника

```

Load the contents of the specified XML stream into this object.  The
existing children and attributes, if any, will first be cleared.
```

<a id="sym-1776567"></a>

## CefXmlObject::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 99 · prototype

```
void CefXmlObject::Set(CefRefPtr<CefXmlObject> object)
```

Комментарий исходника

```

Set the name, children and attributes of this object to a duplicate of the
specified object's contents. The existing children and attributes, if any,
will first be cleared.
```

<a id="sym-1776568"></a>

## CefXmlObject::Append

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 107 · prototype

```
void CefXmlObject::Append(CefRefPtr<CefXmlObject> object,bool overwriteAttributes)
```

Комментарий исходника

```

Append a duplicate of the children and attributes of the specified object
to this object. If |overwriteAttributes| is true then any attributes in
this object that also exist in the specified object will be overwritten
with the new values. The name of this object is not changed.
```

<a id="sym-1776569"></a>

## CefXmlObject::Duplicate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 113 · prototype

```
CefRefPtr<CefXmlObject> CefXmlObject::Duplicate()
```

Комментарий исходника

```

Return a new object with the same name, children and attributes as this
object. The parent of the new object will be NULL.
```

<a id="sym-1776570"></a>

## CefXmlObject::Clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 119 · prototype

```
void CefXmlObject::Clear()
```

Комментарий исходника

```

Clears this object's children and attributes. The name and parenting of
this object are not changed.
```

<a id="sym-1776571"></a>

## CefXmlObject::GetName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 125 · prototype

```
CefString CefXmlObject::GetName()
```

Комментарий исходника

```

Access the object's name. An object name must always be at least one
character long.
```

<a id="sym-1776572"></a>

## CefXmlObject::SetName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 126 · prototype

```
bool CefXmlObject::SetName(const CefString & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776573"></a>

## CefXmlObject::HasParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 132 · prototype

```
bool CefXmlObject::HasParent()
```

Комментарий исходника

```

Access the object's parent. The parent can be NULL if this object has not
been added as the child on another object.
```

<a id="sym-1776574"></a>

## CefXmlObject::GetParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 133 · prototype

```
CefRefPtr<CefXmlObject> CefXmlObject::GetParent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776575"></a>

## CefXmlObject::HasValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 139 · prototype

```
bool CefXmlObject::HasValue()
```

Комментарий исходника

```

Access the object's value. An object cannot have a value if it also has
children. Attempting to set the value while children exist will fail.
```

<a id="sym-1776576"></a>

## CefXmlObject::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 140 · prototype

```
CefString CefXmlObject::GetValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776577"></a>

## CefXmlObject::SetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 141 · prototype

```
bool CefXmlObject::SetValue(const CefString & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776578"></a>

## CefXmlObject::HasAttributes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 146 · prototype

```
bool CefXmlObject::HasAttributes()
```

Комментарий исходника

```

Access the object's attributes. Attributes must have unique names.
```

<a id="sym-1776579"></a>

## CefXmlObject::GetAttributeCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 147 · prototype

```
size_t CefXmlObject::GetAttributeCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776580"></a>

## CefXmlObject::HasAttribute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 148 · prototype

```
bool CefXmlObject::HasAttribute(const CefString & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776581"></a>

## CefXmlObject::GetAttributeValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 149 · prototype

```
CefString CefXmlObject::GetAttributeValue(const CefString & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776582"></a>

## CefXmlObject::SetAttributeValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 150 · prototype

```
bool CefXmlObject::SetAttributeValue(const CefString & name,const CefString & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776583"></a>

## CefXmlObject::GetAttributes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 151 · prototype

```
size_t CefXmlObject::GetAttributes(AttributeMap & attributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776584"></a>

## CefXmlObject::ClearAttributes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 152 · prototype

```
void CefXmlObject::ClearAttributes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776585"></a>

## CefXmlObject::HasChildren

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 161 · prototype

```
bool CefXmlObject::HasChildren()
```

Комментарий исходника

```

Access the object's children. Each object can only have one parent so
attempting to add an object that already has a parent will fail. Removing
a child will set the child's parent to NULL. Adding a child will set the
child's parent to this object. This object's value, if any, will be
cleared if a child is added.
```

<a id="sym-1776586"></a>

## CefXmlObject::GetChildCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 162 · prototype

```
size_t CefXmlObject::GetChildCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776587"></a>

## CefXmlObject::HasChild

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 163 · prototype

```
bool CefXmlObject::HasChild(CefRefPtr<CefXmlObject> child)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776588"></a>

## CefXmlObject::AddChild

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 164 · prototype

```
bool CefXmlObject::AddChild(CefRefPtr<CefXmlObject> child)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776589"></a>

## CefXmlObject::RemoveChild

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 165 · prototype

```
bool CefXmlObject::RemoveChild(CefRefPtr<CefXmlObject> child)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776590"></a>

## CefXmlObject::GetChildren

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 166 · prototype

```
size_t CefXmlObject::GetChildren(ObjectVector & children)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776591"></a>

## CefXmlObject::ClearChildren

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 167 · prototype

```
void CefXmlObject::ClearChildren()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776592"></a>

## CefXmlObject::FindChild

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 172 · prototype

```
CefRefPtr<CefXmlObject> CefXmlObject::FindChild(const CefString & name)
```

Комментарий исходника

```

Find the first child with the specified name.
```

<a id="sym-1776593"></a>

## CefXmlObject::FindChildren

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 177 · prototype

```
size_t CefXmlObject::FindChildren(const CefString & name,ObjectVector & children)
```

Комментарий исходника

```

Find all children with the specified name.
```

<a id="sym-1776594"></a>

## CefXmlObject::~CefXmlObject

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 182 · prototype

```
CefXmlObject::~CefXmlObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776595"></a>

## CefXmlObject::SetParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_xml_object.h, строка 184 · prototype

```
void CefXmlObject::SetParent(CefXmlObject * parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776596"></a>

## CefZipArchive::File::GetData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_zip_archive.h, строка 69 · prototype

```
const unsigned char * CefZipArchive::File::GetData() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776597"></a>

## CefZipArchive::File::GetDataSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_zip_archive.h, строка 74 · prototype

```
size_t CefZipArchive::File::GetDataSize() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776598"></a>

## CefZipArchive::File::GetStreamReader

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_zip_archive.h, строка 79 · prototype

```
CefRefPtr<CefStreamReader> CefZipArchive::File::GetStreamReader() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1776599"></a>

## CefZipArchive::CefZipArchive

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_zip_archive.h, строка 87 · prototype

```
CefZipArchive::CefZipArchive()
```

Комментарий исходника

```

Create a new object.
```

<a id="sym-1776600"></a>

## CefZipArchive::CefZipArchive

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_zip_archive.h, строка 89 · prototype

```
CefZipArchive::CefZipArchive(const CefZipArchive &)
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776601"></a>

## CefZipArchive::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_zip_archive.h, строка 90 · prototype

```
CefZipArchive & CefZipArchive::operator =(const CefZipArchive &)
```

Явное объявление · строки 90–90

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776602"></a>

## CefZipArchive::Load

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_zip_archive.h, строка 99 · prototype

```
size_t CefZipArchive::Load(CefRefPtr<CefStreamReader> stream,const CefString & password,bool overwriteExisting)
```

Комментарий исходника

```

Load the contents of the specified zip archive stream into this object.
If the zip archive requires a password then provide it via |password|.
If |overwriteExisting| is true then any files in this object that also
exist in the specified archive will be replaced with the new files.
Returns the number of files successfully loaded.
```

<a id="sym-1776603"></a>

## CefZipArchive::Clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_zip_archive.h, строка 106 · prototype

```
void CefZipArchive::Clear()
```

Комментарий исходника

```

Clears the contents of this object.
```

<a id="sym-1776604"></a>

## CefZipArchive::GetFileCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_zip_archive.h, строка 111 · prototype

```
size_t CefZipArchive::GetFileCount() const
```

Комментарий исходника

```

Returns the number of files in the archive.
```

<a id="sym-1776605"></a>

## CefZipArchive::HasFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_zip_archive.h, строка 116 · prototype

```
bool CefZipArchive::HasFile(const CefString & fileName) const
```

Комментарий исходника

```

Returns true if the specified file exists and has contents.
```

<a id="sym-1776606"></a>

## CefZipArchive::GetFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_zip_archive.h, строка 121 · prototype

```
CefRefPtr<File> CefZipArchive::GetFile(const CefString & fileName) const
```

Комментарий исходника

```

Returns the specified file.
```

<a id="sym-1776607"></a>

## CefZipArchive::RemoveFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_zip_archive.h, строка 126 · prototype

```
bool CefZipArchive::RemoveFile(const CefString & fileName)
```

Комментарий исходника

```

Removes the specified file.
```

<a id="sym-1776608"></a>

## CefZipArchive::GetFiles

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_zip_archive.h, строка 131 · prototype

```
size_t CefZipArchive::GetFiles(FileMap & map) const
```

Комментарий исходника

```

Returns the map of all files.
```

<a id="sym-1776609"></a>

## CefZipArchive::~CefZipArchive

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/wrapper/cef_zip_archive.h, строка 136 · prototype

```
CefZipArchive::~CefZipArchive()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776610"></a>

## base::AtomicFlag::AtomicFlag

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_atomic_flag.h, строка 59 · prototype

```
base::AtomicFlag::AtomicFlag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776611"></a>

## base::AtomicFlag::AtomicFlag

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_atomic_flag.h, строка 61 · prototype

```
base::AtomicFlag::AtomicFlag(const AtomicFlag &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776612"></a>

## base::AtomicFlag::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_atomic_flag.h, строка 62 · prototype

```
AtomicFlag & base::AtomicFlag::operator =(const AtomicFlag &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776613"></a>

## base::AtomicFlag::~AtomicFlag

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_atomic_flag.h, строка 64 · prototype

```
base::AtomicFlag::~AtomicFlag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776614"></a>

## base::AtomicFlag::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_atomic_flag.h, строка 69 · prototype

```
void base::AtomicFlag::Set()
```

Комментарий исходника

```

Set the flag. Must always be called from the same thread.
```

<a id="sym-1776615"></a>

## base::AtomicFlag::IsSet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_atomic_flag.h, строка 77 · function

```
bool base::AtomicFlag::IsSet() const
```

AST · строки 77–80

```
79 Возвращает flag_.load(std::memory_order_acquire) != 0
```

<a id="sym-1776616"></a>

## base::AtomicFlag::UnsafeResetForTesting

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_atomic_flag.h, строка 86 · prototype

```
void base::AtomicFlag::UnsafeResetForTesting()
```

Комментарий исходника

```

Resets the flag. Be careful when using this: callers might not expect
IsSet() to return false after returning true once.
```

<a id="sym-1776617"></a>

## base::AtomicRefCount::AtomicRefCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_atomic_ref_count.h, строка 57 · function

```
base::AtomicRefCount::AtomicRefCount()
```

AST · строки 57–57

```
57 Инициализирует — : ref_count_(0)
57 Пустое тело функции.
```

<a id="sym-1776618"></a>

## base::AtomicRefCount::AtomicRefCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_atomic_ref_count.h, строка 58 · function

```
base::AtomicRefCount::AtomicRefCount(int initial_value)
```

AST · строки 58–59

```
59 Инициализирует — : ref_count_(initial_value)
59 Пустое тело функции.
```

<a id="sym-1776619"></a>

## base::AtomicRefCount::Increment

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_atomic_ref_count.h, строка 65 · function

```
int base::AtomicRefCount::Increment()
```

Возвращает результат Increment с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает Increment(1)
```

<a id="sym-1776620"></a>

## base::AtomicRefCount::Increment

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_atomic_ref_count.h, строка 71 · function

```
int base::AtomicRefCount::Increment(int increment)
```

Возвращает результат ref_count_.fetch_add с аргументами increment, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–73

```
72 Возвращает ref_count_.fetch_add(increment, std::memory_order_relaxed)
```

<a id="sym-1776621"></a>

## base::AtomicRefCount::Decrement

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_atomic_ref_count.h, строка 80 · function

```
bool base::AtomicRefCount::Decrement()
```

AST · строки 80–86

```
85 Возвращает ref_count_.fetch_sub(1, std::memory_order_acq_rel) != 1
```

<a id="sym-1776622"></a>

## base::AtomicRefCount::IsOne

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_atomic_ref_count.h, строка 96 · function

```
bool base::AtomicRefCount::IsOne() const
```

AST · строки 96–96

```
96 Возвращает ref_count_.load(std::memory_order_acquire) == 1
```

<a id="sym-1776623"></a>

## base::AtomicRefCount::IsZero

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_atomic_ref_count.h, строка 103 · function

```
bool base::AtomicRefCount::IsZero() const
```

AST · строки 103–105

```
104 Возвращает ref_count_.load(std::memory_order_acquire) == 0
```

<a id="sym-1776624"></a>

## base::AtomicRefCount::SubtleRefCountForDebug

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_atomic_ref_count.h, строка 111 · function

```
int base::AtomicRefCount::SubtleRefCountForDebug() const
```

Возвращает результат ref_count_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–113

```
112 Возвращает ref_count_.load(std::memory_order_relaxed)
```

<a id="sym-1776625"></a>

## base::AutoReset::AutoReset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_auto_reset.h, строка 60 · function

```
base::AutoReset::AutoReset(T * scoped_variable,U && new_value)
```

AST · строки 60–63

```
61 Инициализирует — : scoped_variable_(scoped_variable), original_value_( std::exchange(*scoped_variable_, std::forward<U>(new_value)))
63 Пустое тело функции.
```

<a id="sym-1776626"></a>

## base::AutoReset::AutoReset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_auto_reset.h, строка 65 · function

```
base::AutoReset::AutoReset(AutoReset && other)
```

AST · строки 65–67

```
66 Инициализирует — : scoped_variable_(std::exchange(other.scoped_variable_, nullptr)), original_value_(std::move(other.original_value_))
67 Пустое тело функции.
```

<a id="sym-1776627"></a>

## base::AutoReset::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_auto_reset.h, строка 69 · function

```
AutoReset & base::AutoReset::operator =(AutoReset && rhs)
```

Границы Ctags · строки 69–73

```
70 Записывает в scoped_variable_ значение std::exchange(rhs.scoped_variable_, nullptr)
71 Записывает в original_value_ значение std::move(rhs.original_value_)
72 Возвращает *this
```

<a id="sym-1776628"></a>

## base::AutoReset::~AutoReset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_auto_reset.h, строка 75 · function

```
base::AutoReset::~AutoReset()
```

AST · строки 75–79

```
76 Если (scoped_variable_)
77   Записывает в *scoped_variable_ значение std::move(original_value_)
```

<a id="sym-1776629"></a>

## base::BindOnce

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_bind.h, строка 100 · function

```
OnceCallback<cef_internal::MakeUnboundRunType<Functor,Args...>> base::BindOnce(Functor && functor,Args &&...args)
```

AST · строки 100–113

```
101 Операция — static_assert(!cef_internal::IsOnceCallback<std::decay_t<Functor>>() || (std::is_rvalue_reference<Functor&&>() && !std::is_const<std::remove_reference_t<Functor>>()), "BindOnce requires non-const rvalue for OnceCallback binding." " I.e.: base::BindOnce(std::move(callback)).");
106 Операция — static_assert( std::conjunction<cef_internal::AssertBindArgIsNotBasePassed< std::decay_t<Args>>...>::value, "Use std::move() instead of base::Passed() with base::BindOnce()");
111 Возвращает cef_internal::BindImpl<OnceCallback>(std::forward<Functor>(functor), std::forward<Args>(args)...)
```

<a id="sym-1776630"></a>

## base::BindRepeating

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_bind.h, строка 120 · function

```
RepeatingCallback<cef_internal::MakeUnboundRunType<Functor,Args...>> base::BindRepeating(Functor && functor,Args &&...args)
```

AST · строки 120–127

```
121 Операция — static_assert( !cef_internal::IsOnceCallback<std::decay_t<Functor>>(), "BindRepeating cannot bind OnceCallback. Use BindOnce with std::move().");
125 Возвращает cef_internal::BindImpl<RepeatingCallback>( std::forward<Functor>(functor), std::forward<Args>(args)...)
```

<a id="sym-1776631"></a>

## base::BindOnce

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_bind.h, строка 135 · function

```
OnceCallback<Signature> base::BindOnce(OnceCallback<Signature> callback)
```

AST · строки 135–138

```
136 Вызывает CHECK(callback)
137 Возвращает callback
```

<a id="sym-1776632"></a>

## base::BindOnce

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_bind.h, строка 141 · function

```
OnceCallback<Signature> base::BindOnce(RepeatingCallback<Signature> callback)
```

AST · строки 141–144

```
142 Вызывает CHECK(callback)
143 Возвращает callback
```

<a id="sym-1776633"></a>

## base::BindRepeating

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_bind.h, строка 147 · function

```
RepeatingCallback<Signature> base::BindRepeating(RepeatingCallback<Signature> callback)
```

AST · строки 147–151

```
149 Вызывает CHECK(callback)
150 Возвращает callback
```

<a id="sym-1776634"></a>

## base::Unretained

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_bind.h, строка 176 · function

```
cef_internal::UnretainedWrapper<T> base::Unretained(T * o)
```

AST · строки 176–178

```
177 Возвращает cef_internal::UnretainedWrapper<T>(o)
```

<a id="sym-1776635"></a>

## base::RetainedRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_bind.h, строка 202 · function

```
cef_internal::RetainedRefWrapper<T> base::RetainedRef(T * o)
```

AST · строки 202–204

```
203 Возвращает cef_internal::RetainedRefWrapper<T>(o)
```

<a id="sym-1776636"></a>

## base::RetainedRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_bind.h, строка 206 · function

```
cef_internal::RetainedRefWrapper<T> base::RetainedRef(scoped_refptr<T> o)
```

AST · строки 206–208

```
207 Возвращает cef_internal::RetainedRefWrapper<T>(std::move(o))
```

<a id="sym-1776637"></a>

## base::Owned

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_bind.h, строка 235 · function

```
cef_internal::OwnedWrapper<T> base::Owned(T * o)
```

AST · строки 235–237

```
236 Возвращает cef_internal::OwnedWrapper<T>(o)
```

<a id="sym-1776638"></a>

## base::Owned

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_bind.h, строка 240 · function

```
cef_internal::OwnedWrapper<T,Deleter> base::Owned(std::unique_ptr<T,Deleter> && ptr)
```

AST · строки 240–243

```
242 Возвращает cef_internal::OwnedWrapper<T, Deleter>(std::move(ptr))
```

<a id="sym-1776639"></a>

## base::OwnedRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_bind.h, строка 278 · function

```
cef_internal::OwnedRefWrapper<std::decay_t<T>> base::OwnedRef(T && t)
```

AST · строки 278–280

```
279 Возвращает cef_internal::OwnedRefWrapper<std::decay_t<T>>(std::forward<T>(t))
```

<a id="sym-1776640"></a>

## base::Passed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_bind.h, строка 330 · function

```
cef_internal::PassedWrapper<T> base::Passed(T && scoper)
```

AST · строки 330–332

```
331 Возвращает cef_internal::PassedWrapper<T>(std::move(scoper))
```

<a id="sym-1776641"></a>

## base::Passed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_bind.h, строка 334 · function

```
cef_internal::PassedWrapper<T> base::Passed(T * scoper)
```

AST · строки 334–336

```
335 Возвращает cef_internal::PassedWrapper<T>(std::move(*scoper))
```

<a id="sym-1776642"></a>

## base::IgnoreResult

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_bind.h, строка 358 · function

```
cef_internal::IgnoreResultHelper<T> base::IgnoreResult(T data)
```

AST · строки 358–360

```
359 Возвращает cef_internal::IgnoreResultHelper<T>(std::move(data))
```

<a id="sym-1776643"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 93 · prototype

```
base::OnceCallback::OnceCallback()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776644"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 94 · prototype

```
base::OnceCallback::OnceCallback(std::nullptr_t)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776645"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 96 · function

```
base::OnceCallback::OnceCallback(cef_internal::BindStateBase * bind_state)
```

AST · строки 96–97

```
97 Инициализирует — : cef_internal::CallbackBase(bind_state)
97 Пустое тело функции.
```

<a id="sym-1776646"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 99 · prototype

```
base::OnceCallback::OnceCallback(const OnceCallback &)
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776647"></a>

## base::OnceCallback::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 100 · prototype

```
OnceCallback & base::OnceCallback::operator =(const OnceCallback &)
```

Явное объявление · строки 100–100

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776648"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 102 · prototype

```
base::OnceCallback::OnceCallback(OnceCallback &&)
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776649"></a>

## base::OnceCallback::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 103 · prototype

```
OnceCallback & base::OnceCallback::operator =(OnceCallback &&)
```

Явное объявление · строки 103–103

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1776650"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 105 · function

```
base::OnceCallback::OnceCallback(RepeatingCallback<RunType> other)
```

AST · строки 105–106

```
106 Инициализирует — : cef_internal::CallbackBase(std::move(other))
106 Пустое тело функции.
```

<a id="sym-1776651"></a>

## base::OnceCallback::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 108 · function

```
OnceCallback & base::OnceCallback::operator =(RepeatingCallback<RunType> other)
```

Границы Ctags · строки 108–111

```
109 Записывает в static_cast<cef_internal::CallbackBase&>(*this) значение std::move(other)
110 Возвращает *this
```

<a id="sym-1776652"></a>

## base::OnceCallback::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 113 · function

```
R base::OnceCallback::Run(Args...args) const
```

AST · строки 113–118

```
114 Операция — static_assert(!sizeof(*this), "OnceCallback::Run() may only be invoked on a non-const " "rvalue, i.e. std::move(callback).Run().");
117 Вызывает NOTREACHED()
```

<a id="sym-1776653"></a>

## base::OnceCallback::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 120 · function

```
R base::OnceCallback::Run(Args...args)
```

AST · строки 120–129

```
125 Объявляет — OnceCallback cb = std::move(*this);
126 Объявляет — PolymorphicInvoke f = reinterpret_cast<PolymorphicInvoke>(cb.polymorphic_invoke());
128 Возвращает f(cb.bind_state_.get(), std::forward<Args>(args)...)
```

<a id="sym-1776654"></a>

## base::OnceCallback::Then

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 142 · function

```
OnceCallback<ThenR (Args...)> base::OnceCallback::Then(OnceCallback<ThenR (ThenArgs...)> then)
```

AST · строки 142–148

```
143 Вызывает CHECK(then)
144 Возвращает BindOnce( cef_internal::ThenHelper< OnceCallback, OnceCallback<ThenR(ThenArgs...)>>::CreateTrampoline(), std::move(*this), std::move(then))
```

<a id="sym-1776655"></a>

## base::OnceCallback::Then

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 154 · function

```
OnceCallback<ThenR (Args...)> base::OnceCallback::Then(RepeatingCallback<ThenR (ThenArgs...)> then)
```

AST · строки 154–162

```
156 Вызывает CHECK(then)
157 Возвращает BindOnce( cef_internal::ThenHelper< OnceCallback, RepeatingCallback<ThenR(ThenArgs...)>>::CreateTrampoline(), std::move(*this), std::move(then))
```

<a id="sym-1776656"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 174 · prototype

```
base::RepeatingCallback::RepeatingCallback()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776657"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 175 · prototype

```
base::RepeatingCallback::RepeatingCallback(std::nullptr_t)
```

Явное объявление · строки 175–175

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776658"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 177 · function

```
base::RepeatingCallback::RepeatingCallback(cef_internal::BindStateBase * bind_state)
```

AST · строки 177–178

```
178 Инициализирует — : cef_internal::CallbackBaseCopyable(bind_state)
178 Пустое тело функции.
```

<a id="sym-1776659"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 181 · prototype

```
base::RepeatingCallback::RepeatingCallback(const RepeatingCallback &)
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776660"></a>

## base::RepeatingCallback::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 182 · prototype

```
RepeatingCallback & base::RepeatingCallback::operator =(const RepeatingCallback &)
```

Явное объявление · строки 182–182

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1776661"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 183 · prototype

```
base::RepeatingCallback::RepeatingCallback(RepeatingCallback &&)
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776662"></a>

## base::RepeatingCallback::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 184 · prototype

```
RepeatingCallback & base::RepeatingCallback::operator =(RepeatingCallback &&)
```

Явное объявление · строки 184–184

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1776663"></a>

## base::RepeatingCallback::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 186 · function

```
bool base::RepeatingCallback::operator ==(const RepeatingCallback & other) const
```

Возвращает результат EqualsInternal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–188

```
187 Возвращает EqualsInternal(other)
```

<a id="sym-1776664"></a>

## base::RepeatingCallback::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 190 · function

```
bool base::RepeatingCallback::operator !=(const RepeatingCallback & other) const
```

AST · строки 190–192

```
191 Возвращает !operator==(other)
```

<a id="sym-1776665"></a>

## base::RepeatingCallback::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 194 · function

```
R base::RepeatingCallback::Run(Args...args) const
```

AST · строки 194–198

```
195 Объявляет — PolymorphicInvoke f = reinterpret_cast<PolymorphicInvoke>(this->polymorphic_invoke());
197 Возвращает f(this->bind_state_.get(), std::forward<Args>(args)...)
```

<a id="sym-1776666"></a>

## base::RepeatingCallback::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 200 · function

```
R base::RepeatingCallback::Run(Args...args)
```

AST · строки 200–209

```
205 Объявляет — RepeatingCallback cb = std::move(*this);
206 Объявляет — PolymorphicInvoke f = reinterpret_cast<PolymorphicInvoke>(cb.polymorphic_invoke());
208 Возвращает f(std::move(cb).bind_state_.get(), std::forward<Args>(args)...)
```

<a id="sym-1776667"></a>

## base::RepeatingCallback::Then

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 224 · function

```
RepeatingCallback<ThenR (Args...)> base::RepeatingCallback::Then(RepeatingCallback<ThenR (ThenArgs...)> then) const
```

AST · строки 224–232

```
226 Вызывает CHECK(then)
227 Возвращает BindRepeating( cef_internal::ThenHelper< RepeatingCallback, RepeatingCallback<ThenR(ThenArgs...)>>::CreateTrampoline(), *this, std::move(then))
```

<a id="sym-1776668"></a>

## base::RepeatingCallback::Then

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback.h, строка 235 · function

```
RepeatingCallback<ThenR (Args...)> base::RepeatingCallback::Then(RepeatingCallback<ThenR (ThenArgs...)> then)
```

AST · строки 235–243

```
237 Вызывает CHECK(then)
238 Возвращает BindRepeating( cef_internal::ThenHelper< RepeatingCallback, RepeatingCallback<ThenR(ThenArgs...)>>::CreateTrampoline(), std::move(*this), std::move(then))
```

<a id="sym-1776669"></a>

## base::internal::OnceCallbackHolder::OnceCallbackHolder

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 113 · function

```
base::internal::OnceCallbackHolder::OnceCallbackHolder(OnceCallback<void (Args...)> callback,bool ignore_extra_runs)
```

AST · строки 113–117

```
115 Инициализирует — : callback_(std::move(callback)), ignore_extra_runs_(ignore_extra_runs)
116 Вызывает DCHECK(callback_)
```

<a id="sym-1776670"></a>

## base::internal::OnceCallbackHolder::OnceCallbackHolder

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 118 · prototype

```
base::internal::OnceCallbackHolder::OnceCallbackHolder(const OnceCallbackHolder &)
```

Явное объявление · строки 118–118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776671"></a>

## base::internal::OnceCallbackHolder::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 119 · prototype

```
OnceCallbackHolder & base::internal::OnceCallbackHolder::operator =(const OnceCallbackHolder &)
```

Явное объявление · строки 119–119

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776672"></a>

## base::internal::OnceCallbackHolder::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 121 · function

```
void base::internal::OnceCallbackHolder::Run(Args...args)
```

AST · строки 121–130

```
122 Если (has_run_.exchange(true))
123   Операция — CHECK(ignore_extra_runs_) << "Both OnceCallbacks returned by " "base::SplitOnceCallback() were run. " "At most one of the pair should be run."
126   Завершает вызов без значения
128 Вызывает DCHECK(callback_)
129 Вызывает std::move(callback_).Run(std::forward<Args>(args)...)
```

<a id="sym-1776673"></a>

## base::AdaptCallbackForRepeating

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 151 · function

```
RepeatingCallback<void (Args...)> base::AdaptCallbackForRepeating(OnceCallback<void (Args...)> callback)
```

AST · строки 151–157

```
153 Операция — using Helper = internal::OnceCallbackHolder<Args...>;
154 Возвращает base::BindRepeating( &Helper::Run, std::make_unique<Helper>(std::move(callback), /*ignore_extra_runs=*/true))
```

<a id="sym-1776674"></a>

## base::SplitOnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 166 · function

```
std::pair<OnceCallback<void (Args...)>,OnceCallback<void (Args...)>> base::SplitOnceCallback(OnceCallback<void (Args...)> callback)
```

AST · строки 166–172

```
167 Операция — using Helper = internal::OnceCallbackHolder<Args...>;
168 Объявляет — auto wrapped_once = base::BindRepeating( &Helper::Run, std::make_unique<Helper>(std::move(callback), /*ignore_extra_runs=*/false));
171 Возвращает std::make_pair(wrapped_once, wrapped_once)
```

<a id="sym-1776675"></a>

## base::ScopedClosureRunner::ScopedClosureRunner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 182 · prototype

```
base::ScopedClosureRunner::ScopedClosureRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776676"></a>

## base::ScopedClosureRunner::ScopedClosureRunner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 183 · prototype

```
base::ScopedClosureRunner::ScopedClosureRunner(OnceClosure closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776677"></a>

## base::ScopedClosureRunner::ScopedClosureRunner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 184 · prototype

```
base::ScopedClosureRunner::ScopedClosureRunner(ScopedClosureRunner && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776678"></a>

## base::ScopedClosureRunner::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 189 · prototype

```
ScopedClosureRunner & base::ScopedClosureRunner::operator =(ScopedClosureRunner && other)
```

Комментарий исходника

```
Runs the current closure if it's set, then replaces it with the closure
from |other|. This is akin to how unique_ptr frees the contained pointer in
its move assignment operator. If you need to explicitly avoid running any
current closure, use ReplaceClosure().
```

<a id="sym-1776679"></a>

## base::ScopedClosureRunner::~ScopedClosureRunner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 190 · prototype

```
base::ScopedClosureRunner::~ScopedClosureRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776680"></a>

## base::ScopedClosureRunner::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 192 · function

```
base::ScopedClosureRunner::operator bool() const
```

Границы Ctags · строки 192–192

```
192 Возвращает !!closure_
```

<a id="sym-1776681"></a>

## base::ScopedClosureRunner::RunAndReset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 195 · prototype

```
void base::ScopedClosureRunner::RunAndReset()
```

Комментарий исходника

```
Calls the current closure and resets it, so it wont be called again.
```

<a id="sym-1776682"></a>

## base::ScopedClosureRunner::ReplaceClosure

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 198 · prototype

```
void base::ScopedClosureRunner::ReplaceClosure(OnceClosure closure)
```

Комментарий исходника

```
Replaces closure with the new one releasing the old one without calling it.
```

<a id="sym-1776683"></a>

## base::ScopedClosureRunner::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 201 · prototype

```
OnceClosure base::ScopedClosureRunner::Release()
```

Комментарий исходника

```
Releases the Closure without calling.
```

<a id="sym-1776684"></a>

## base::NullCallback::operator RepeatingCallback<R(Args...)>

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 213 · function

```
base::NullCallback::operator RepeatingCallback<R(Args...)>() const
```

Границы Ctags · строки 213–215

```
214 Возвращает RepeatingCallback<R(Args...)>()
```

<a id="sym-1776685"></a>

## base::NullCallback::operator OnceCallback<R(Args...)>

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 217 · function

```
base::NullCallback::operator OnceCallback<R(Args...)>() const
```

Границы Ctags · строки 217–219

```
218 Возвращает OnceCallback<R(Args...)>()
```

<a id="sym-1776686"></a>

## base::DoNothing::operator RepeatingCallback<void(Args...)>

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 228 · function

```
base::DoNothing::operator RepeatingCallback<void(Args...)>() const
```

Границы Ctags · строки 228–230

```
229 Возвращает Repeatedly<Args...>()
```

<a id="sym-1776687"></a>

## base::DoNothing::operator OnceCallback<void(Args...)>

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 232 · function

```
base::DoNothing::operator OnceCallback<void(Args...)>() const
```

Границы Ctags · строки 232–234

```
233 Возвращает Once<Args...>()
```

<a id="sym-1776688"></a>

## base::DoNothing::Repeatedly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 238 · function

```
RepeatingCallback<void (Args...)> base::DoNothing::Repeatedly()
```

AST · строки 238–240

```
239 Возвращает BindRepeating([](Args... args) {})
```

<a id="sym-1776689"></a>

## base::DoNothing::Repeatedly::__anonad956c750102

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 239 · function

```
base::DoNothing::Repeatedly::__anonad956c750102(Args... args)
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — []
239 Пустое тело функции.
```

<a id="sym-1776690"></a>

## base::DoNothing::Once

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 242 · function

```
OnceCallback<void (Args...)> base::DoNothing::Once()
```

AST · строки 242–244

```
243 Возвращает BindOnce([](Args... args) {})
```

<a id="sym-1776691"></a>

## base::DoNothing::Once::__anonad956c750202

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 243 · function

```
base::DoNothing::Once::__anonad956c750202(Args... args)
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — []
243 Пустое тело функции.
```

<a id="sym-1776692"></a>

## base::DeletePointer

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_helpers.h, строка 253 · function

```
void base::DeletePointer(T * obj)
```

AST · строки 253–255

```
254 Операция — delete obj
```

<a id="sym-1776693"></a>

## base::CallbackListSubscription::CallbackListSubscription

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 128 · prototype

```
base::CallbackListSubscription::CallbackListSubscription()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776694"></a>

## base::CallbackListSubscription::CallbackListSubscription

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 129 · prototype

```
base::CallbackListSubscription::CallbackListSubscription(CallbackListSubscription && subscription)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776695"></a>

## base::CallbackListSubscription::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 130 · prototype

```
CallbackListSubscription & base::CallbackListSubscription::operator =(CallbackListSubscription && subscription)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776696"></a>

## base::CallbackListSubscription::~CallbackListSubscription

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 131 · prototype

```
base::CallbackListSubscription::~CallbackListSubscription()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776697"></a>

## base::CallbackListSubscription::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 133 · function

```
base::CallbackListSubscription::operator bool() const
```

Границы Ctags · строки 133–133

```
133 Возвращает !!closure_
```

<a id="sym-1776698"></a>

## base::CallbackListSubscription::CallbackListSubscription

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 139 · prototype

```
base::CallbackListSubscription::CallbackListSubscription(base::OnceClosure closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776699"></a>

## base::CallbackListSubscription::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 141 · prototype

```
void base::CallbackListSubscription::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776700"></a>

## base::internal::EraseIf

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 150 · function

```
size_t base::internal::EraseIf(std::list<T,Allocator> & container,Predicate pred)
```

AST · строки 150–154

```
151 Объявляет — size_t old_size = container.size();
152 Вызывает container.remove_if(pred)
153 Возвращает old_size - container.size()
```

<a id="sym-1776701"></a>

## base::internal::CallbackListBase::CallbackListBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 185 · prototype

```
base::internal::CallbackListBase::CallbackListBase()
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776702"></a>

## base::internal::CallbackListBase::CallbackListBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 186 · prototype

```
base::internal::CallbackListBase::CallbackListBase(const CallbackListBase &)
```

Явное объявление · строки 186–186

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776703"></a>

## base::internal::CallbackListBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 187 · prototype

```
CallbackListBase & base::internal::CallbackListBase::operator =(const CallbackListBase &)
```

Явное объявление · строки 187–187

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776704"></a>

## base::internal::CallbackListBase::~CallbackListBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 189 · function

```
base::internal::CallbackListBase::~CallbackListBase()
```

Передаёт управление CHECK с аргументами !iterating_. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает CHECK(!iterating_)
```

<a id="sym-1776705"></a>

## base::internal::CallbackListBase::Add

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 196 · function

```
CallbackListSubscription base::internal::CallbackListBase::Add(CallbackType cb)
```

AST · строки 196–201

```
197 Вызывает DCHECK(!cb.is_null())
198 Возвращает CallbackListSubscription(base::BindOnce( &CallbackListBase::CancelCallback, weak_ptr_factory_.GetWeakPtr(), callbacks_.insert(callbacks_.end(), std::move(cb))))
```

<a id="sym-1776706"></a>

## base::internal::CallbackListBase::AddUnsafe

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 209 · function

```
void base::internal::CallbackListBase::AddUnsafe(CallbackType cb)
```

AST · строки 209–212

```
210 Вызывает DCHECK(!cb.is_null())
211 Вызывает callbacks_.push_back(std::move(cb))
```

<a id="sym-1776707"></a>

## base::internal::CallbackListBase::set_removal_callback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 216 · function

```
void base::internal::CallbackListBase::set_removal_callback(const RepeatingClosure & removal_callback)
```

Выполняет присваивание removal_callback_ из removal_callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–218

```
217 Записывает в removal_callback_ значение removal_callback
```

<a id="sym-1776708"></a>

## base::internal::CallbackListBase::empty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 222 · function

```
bool base::internal::CallbackListBase::empty() const
```

AST · строки 222–225

```
223 Возвращает std::all_of(callbacks_.cbegin(), callbacks_.cend(), [](const auto& callback) { return callback.is_null(); })
```

<a id="sym-1776709"></a>

## base::internal::CallbackListBase::empty::__anon683fa97e0102

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 224 · function

```
base::internal::CallbackListBase::empty::__anon683fa97e0102(const auto& callback)
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — []
224 Возвращает callback.is_null()
```

<a id="sym-1776710"></a>

## base::internal::CallbackListBase::Notify

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 244 · function

```
void base::internal::CallbackListBase::Notify(RunArgs &&...args)
```

AST · строки 244–291

```
245 Если (empty())
246   Завершает вызов без значения
250 Объявляет — AutoReset<bool> iterating(&iterating_, true);
255 Объявляет — const auto next_valid = [this](const auto it) { return std::find_if_not(it, callbacks_.end(), [](const auto& callback) { return callback.is_null(); }); };
260 Цикл — for (auto it = next_valid(callbacks_.begin()); it != callbacks_.end(); it = next_valid(it))
264   Вызывает static_cast<CallbackListImpl*>(this)->RunCallback(it++, args...)
272 Если (iterating_)
273   Завершает вызов без значения
278 Объявляет — const size_t erased_callbacks = EraseIf(callbacks_, [](const auto& cb) { return cb.is_null(); });
287 Если (removal_callback_ && (erased_callbacks || IsOnceCallback<CallbackType>::value))
289   Вызывает removal_callback_.Run()
```

<a id="sym-1776711"></a>

## base::internal::CallbackListBase::Notify::__anon683fa97e0202

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 255 · function

```
base::internal::CallbackListBase::Notify::__anon683fa97e0202(const auto it)
```

Лямбда AST · строки 255–259

```
255 Захват лямбды — [this]
256 Возвращает std::find_if_not(it, callbacks_.end(), [](const auto& callback) { return callback.is_null(); })
```

<a id="sym-1776712"></a>

## base::internal::CallbackListBase::Notify::__anon683fa97e0202::__anon683fa97e0302

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 256 · function

```
base::internal::CallbackListBase::Notify::__anon683fa97e0202::__anon683fa97e0302(const auto& callback)
```

Лямбда AST · строки 256–258

```
256 Захват лямбды — []
257 Возвращает callback.is_null()
```

<a id="sym-1776713"></a>

## base::internal::CallbackListBase::Notify::__anon683fa97e0402

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 279 · function

```
base::internal::CallbackListBase::Notify::__anon683fa97e0402(const auto& cb)
```

Лямбда AST · строки 279–279

```
279 Захват лямбды — []
279 Возвращает cb.is_null()
```

<a id="sym-1776714"></a>

## base::internal::CallbackListBase::CancelCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 301 · function

```
void base::internal::CallbackListBase::CancelCallback(const typename Callbacks::iterator & it)
```

AST · строки 301–318

```
302 Если (static_cast<CallbackListImpl*>(this)->CancelNullCallback(it))
303   Завершает вызов без значения
306 Если (iterating_)
311   Вызывает it->Reset()
312 Иначе
313   Вызывает callbacks_.erase(it)
314   Если (removal_callback_)
315     Вызывает removal_callback_.Run()
```

<a id="sym-1776715"></a>

## base::OnceCallbackList::RunCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 341 · function

```
void base::OnceCallbackList::RunCallback(typename Traits::Callbacks::iterator it,RunArgs &&...args)
```

AST · строки 341–349

```
344 Вызывает null_callbacks_.splice(null_callbacks_.end(), this->callbacks_, it)
348 Вызывает std::move(*it).Run(args...)
```

<a id="sym-1776716"></a>

## base::OnceCallbackList::CancelNullCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 353 · function

```
bool base::OnceCallbackList::CancelNullCallback(const typename Traits::Callbacks::iterator & it)
```

AST · строки 353–359

```
354 Если (it->is_null())
355   Вызывает null_callbacks_.erase(it)
356   Возвращает true
358 Возвращает false
```

<a id="sym-1776717"></a>

## base::RepeatingCallbackList::RunCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 376 · function

```
void base::RepeatingCallbackList::RunCallback(typename Traits::Callbacks::iterator it,RunArgs &&...args)
```

Передаёт управление it->Run с аргументами args.... Сам вызов записан как отдельная инструкция.

AST · строки 376–380

```
379 Вызывает it->Run(args...)
```

<a id="sym-1776718"></a>

## base::RepeatingCallbackList::CancelNullCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_callback_list.h, строка 384 · function

```
bool base::RepeatingCallbackList::CancelNullCallback(const typename Traits::Callbacks::iterator & it)
```

AST · строки 384–390

```
388 Вызывает DCHECK(!it->is_null())
389 Возвращает false
```

<a id="sym-1776719"></a>

## base::internal::CancelableCallbackImpl::CancelableCallbackImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_cancelable_callback.h, строка 104 · prototype

```
base::internal::CancelableCallbackImpl::CancelableCallbackImpl()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776720"></a>

## base::internal::CancelableCallbackImpl::CancelableCallbackImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_cancelable_callback.h, строка 105 · prototype

```
base::internal::CancelableCallbackImpl::CancelableCallbackImpl(const CancelableCallbackImpl &)
```

Явное объявление · строки 105–105

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776721"></a>

## base::internal::CancelableCallbackImpl::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_cancelable_callback.h, строка 106 · prototype

```
CancelableCallbackImpl & base::internal::CancelableCallbackImpl::operator =(const CancelableCallbackImpl &)
```

Явное объявление · строки 106–106

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776722"></a>

## base::internal::CancelableCallbackImpl::CancelableCallbackImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_cancelable_callback.h, строка 109 · function

```
base::internal::CancelableCallbackImpl::CancelableCallbackImpl(CallbackType callback)
```

AST · строки 109–112

```
110 Инициализирует — : callback_(std::move(callback))
111 Вызывает DCHECK(callback_)
```

<a id="sym-1776723"></a>

## base::internal::CancelableCallbackImpl::~CancelableCallbackImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_cancelable_callback.h, строка 114 · prototype

```
base::internal::CancelableCallbackImpl::~CancelableCallbackImpl()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776724"></a>

## base::internal::CancelableCallbackImpl::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_cancelable_callback.h, строка 117 · function

```
void base::internal::CancelableCallbackImpl::Cancel()
```

AST · строки 117–120

```
118 Вызывает weak_ptr_factory_.InvalidateWeakPtrs()
119 Вызывает callback_.Reset()
```

<a id="sym-1776725"></a>

## base::internal::CancelableCallbackImpl::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_cancelable_callback.h, строка 123 · function

```
bool base::internal::CancelableCallbackImpl::IsCancelled() const
```

Возвращает результат callback_.is_null без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает callback_.is_null()
```

<a id="sym-1776726"></a>

## base::internal::CancelableCallbackImpl::Reset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_cancelable_callback.h, строка 127 · function

```
void base::internal::CancelableCallbackImpl::Reset(CallbackType callback)
```

AST · строки 127–132

```
128 Вызывает DCHECK(callback)
130 Вызывает Cancel()
131 Записывает в callback_ значение std::move(callback)
```

<a id="sym-1776727"></a>

## base::internal::CancelableCallbackImpl::callback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_cancelable_callback.h, строка 135 · function

```
CallbackType base::internal::CancelableCallbackImpl::callback() const
```

AST · строки 135–142

```
136 Если (!callback_)
137   Возвращает CallbackType()
139 Объявляет — CallbackType forwarder;
140 Вызывает MakeForwarder(&forwarder)
141 Возвращает forwarder
```

<a id="sym-1776728"></a>

## base::internal::CancelableCallbackImpl::MakeForwarder

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_cancelable_callback.h, строка 146 · function

```
void base::internal::CancelableCallbackImpl::MakeForwarder(RepeatingCallback<void (Args...)> * out) const
```

AST с фрагментами · строки 146–150

```
147 Операция — using ForwarderType = void (CancelableCallbackImpl::*)(Args...);
148 Объявляет — ForwarderType forwarder = &CancelableCallbackImpl::ForwardRepeating;
149 Записывает в *out значение BindRepeating(forwarder, weak_ptr_factory_.GetWeakPtr())
```

<a id="sym-1776729"></a>

## base::internal::CancelableCallbackImpl::MakeForwarder

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_cancelable_callback.h, строка 153 · function

```
void base::internal::CancelableCallbackImpl::MakeForwarder(OnceCallback<void (Args...)> * out) const
```

AST с фрагментами · строки 153–157

```
154 Операция — using ForwarderType = void (CancelableCallbackImpl::*)(Args...);
155 Объявляет — ForwarderType forwarder = &CancelableCallbackImpl::ForwardOnce;
156 Записывает в *out значение BindOnce(forwarder, weak_ptr_factory_.GetWeakPtr())
```

<a id="sym-1776730"></a>

## base::internal::CancelableCallbackImpl::ForwardRepeating

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_cancelable_callback.h, строка 160 · function

```
void base::internal::CancelableCallbackImpl::ForwardRepeating(Args...args)
```

AST · строки 160–162

```
161 Вызывает callback_.Run(std::forward<Args>(args)...)
```

<a id="sym-1776731"></a>

## base::internal::CancelableCallbackImpl::ForwardOnce

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_cancelable_callback.h, строка 165 · function

```
void base::internal::CancelableCallbackImpl::ForwardOnce(Args...args)
```

AST · строки 165–168

```
166 Вызывает weak_ptr_factory_.InvalidateWeakPtrs()
167 Вызывает std::move(callback_).Run(std::forward<Args>(args)...)
```

<a id="sym-1776732"></a>

## AnalyzerNoReturn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_compiler_specific.h, строка 325 · function

```
bool AnalyzerNoReturn()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 325–327

```
326 Возвращает false
```

<a id="sym-1776733"></a>

## AnalyzerAssumeTrue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_compiler_specific.h, строка 329 · function

```
bool AnalyzerAssumeTrue(bool arg)
```

AST · строки 329–333

```
332 Возвращает arg || AnalyzerNoReturn()
```

<a id="sym-1776734"></a>

## CefDumpWithoutCrashing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_dump_without_crashing.h, строка 62 · prototype

```
bool CefDumpWithoutCrashing(long long mseconds_between_dumps=kOneDayInMilliseconds,const char * function_name=__builtin_FUNCTION (),const char * file_name=__builtin_FILE (),int line_number=__builtin_LINE ())
```

Комментарий исходника

```

CefDumpWithoutCrashing allows for generating crash dumps with a throttling
mechanism, preventing frequent dumps from being generated in a short period
of time from the same location. The |function_name|, |file_name|, and
|line_number| determine the location of the dump. The
|mseconds_between_dumps| is an interval between consecutive dumps in
milliseconds from the same location.

Returns true if the dump was successfully generated, false otherwise.
```

<a id="sym-1776735"></a>

## CefDumpWithoutCrashingUnthrottled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_dump_without_crashing.h, строка 74 · prototype

```
bool CefDumpWithoutCrashingUnthrottled()
```

Комментарий исходника

```

CefDumpWithoutCrashingUnthrottled allows for immediate crash dumping without
any throttling constraints.

Returns true if the dump was successfully generated, false otherwise.
```

<a id="sym-1776736"></a>

## base::cef_internal::Lock::Lock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 58 · function

```
base::cef_internal::Lock::Lock()
```

AST · строки 58–58

```
58 Инициализирует — : lock_()
58 Пустое тело функции.
```

<a id="sym-1776737"></a>

## base::cef_internal::Lock::Lock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 60 · prototype

```
base::cef_internal::Lock::Lock(const Lock &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776738"></a>

## base::cef_internal::Lock::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 61 · prototype

```
Lock & base::cef_internal::Lock::operator =(const Lock &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776739"></a>

## base::cef_internal::Lock::~Lock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 63 · function

```
base::cef_internal::Lock::~Lock()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1776740"></a>

## base::cef_internal::Lock::Acquire

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 64 · function

```
void base::cef_internal::Lock::Acquire()
```

Передаёт управление lock_.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает lock_.Lock()
```

<a id="sym-1776741"></a>

## base::cef_internal::Lock::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 65 · function

```
void base::cef_internal::Lock::Release()
```

Передаёт управление lock_.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает lock_.Unlock()
```

<a id="sym-1776742"></a>

## base::cef_internal::Lock::Try

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 73 · function

```
bool base::cef_internal::Lock::Try()
```

Возвращает результат lock_.Try без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает lock_.Try()
```

<a id="sym-1776743"></a>

## base::cef_internal::Lock::AssertAcquired

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 76 · function

```
void base::cef_internal::Lock::AssertAcquired() const
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1776744"></a>

## base::cef_internal::Lock::CheckHeldAndUnmark

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 111 · prototype

```
void base::cef_internal::Lock::CheckHeldAndUnmark()
```

Комментарий исходника

```
Members and routines taking care of locks assertions.
Note that this checks for recursive locks and allows them
if the variable is set.  This is allowed by the underlying implementation
on windows but not on Posix, so we're doing unneeded checks on Posix.
It's worth it to share the code.
```

<a id="sym-1776745"></a>

## base::cef_internal::Lock::CheckUnheldAndMark

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 112 · prototype

```
void base::cef_internal::Lock::CheckUnheldAndMark()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776746"></a>

## base::cef_internal::AutoLock::AutoLock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 130 · function

```
base::cef_internal::AutoLock::AutoLock(Lock & lock)
```

AST · строки 130–130

```
130 Инициализирует — : lock_(lock)
130 Вызывает lock_.Acquire()
```

<a id="sym-1776747"></a>

## base::cef_internal::AutoLock::AutoLock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 132 · function

```
base::cef_internal::AutoLock::AutoLock(Lock & lock,const AlreadyAcquired &)
```

AST · строки 132–134

```
132 Инициализирует — : lock_(lock)
133 Вызывает lock_.AssertAcquired()
```

<a id="sym-1776748"></a>

## base::cef_internal::AutoLock::AutoLock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 136 · prototype

```
base::cef_internal::AutoLock::AutoLock(const AutoLock &)
```

Явное объявление · строки 136–136

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776749"></a>

## base::cef_internal::AutoLock::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 137 · prototype

```
AutoLock & base::cef_internal::AutoLock::operator =(const AutoLock &)
```

Явное объявление · строки 137–137

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776750"></a>

## base::cef_internal::AutoLock::~AutoLock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 139 · function

```
base::cef_internal::AutoLock::~AutoLock()
```

AST · строки 139–142

```
140 Вызывает lock_.AssertAcquired()
141 Вызывает lock_.Release()
```

<a id="sym-1776751"></a>

## base::cef_internal::AutoUnlock::AutoUnlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 154 · function

```
base::cef_internal::AutoUnlock::AutoUnlock(Lock & lock)
```

AST · строки 154–158

```
154 Инициализирует — : lock_(lock)
156 Вызывает lock_.AssertAcquired()
157 Вызывает lock_.Release()
```

<a id="sym-1776752"></a>

## base::cef_internal::AutoUnlock::AutoUnlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 160 · prototype

```
base::cef_internal::AutoUnlock::AutoUnlock(const AutoUnlock &)
```

Явное объявление · строки 160–160

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776753"></a>

## base::cef_internal::AutoUnlock::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 161 · prototype

```
AutoUnlock & base::cef_internal::AutoUnlock::operator =(const AutoUnlock &)
```

Явное объявление · строки 161–161

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776754"></a>

## base::cef_internal::AutoUnlock::~AutoUnlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_lock.h, строка 163 · function

```
base::cef_internal::AutoUnlock::~AutoUnlock()
```

Передаёт управление lock_.Acquire без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–163

```
163 Вызывает lock_.Acquire()
```

<a id="sym-1776755"></a>

## cef::logging::GetMinLogLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 193 · function

```
int cef::logging::GetMinLogLevel()
```

Возвращает результат cef_get_min_log_level без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–195

```
194 Возвращает cef_get_min_log_level()
```

<a id="sym-1776756"></a>

## cef::logging::GetVlogLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 200 · function

```
int cef::logging::GetVlogLevel(const char (& file)[N])
```

Возвращает результат cef_get_vlog_level с аргументами file, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–202

```
201 Возвращает cef_get_vlog_level(file, N)
```

<a id="sym-1776757"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 383 · function

```
std::string * cef::logging::MakeCheckOpString(const t1 & v1,const t2 & v2,const char * names)
```

AST · строки 383–388

```
384 Объявляет — std::ostringstream ss;
385 Операция — ss << names << " (" << v1 << " vs. " << v2 << ")"
386 Объявляет — std::string* msg = new std::string(ss.str());
387 Возвращает msg
```

<a id="sym-1776758"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 394 · prototype

```
std::string * cef::logging::MakeCheckOpString(const int &,const int &,const char * names)
```

Комментарий исходника

```
Commonly used instantiations of MakeCheckOpString<>. Explicitly instantiated
in logging.cc.
```

<a id="sym-1776759"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 397 · prototype

```
std::string * cef::logging::MakeCheckOpString(const unsigned long &,const unsigned long &,const char * names)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776760"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 401 · prototype

```
std::string * cef::logging::MakeCheckOpString(const unsigned long &,const unsigned int &,const char * names)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776761"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 405 · prototype

```
std::string * cef::logging::MakeCheckOpString(const unsigned int &,const unsigned long &,const char * names)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776762"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 409 · prototype

```
std::string * cef::logging::MakeCheckOpString(const std::string &,const std::string &,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776763"></a>

## cef::logging::LogMessage::LogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 593 · prototype

```
cef::logging::LogMessage::LogMessage(const char * file,int line,LogSeverity severity)
```

Комментарий исходника

```
Used for LOG(severity).
```

<a id="sym-1776764"></a>

## cef::logging::LogMessage::LogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 597 · prototype

```
cef::logging::LogMessage::LogMessage(const char * file,int line,std::string * result)
```

Комментарий исходника

```
Used for CHECK_EQ(), etc. Takes ownership of the given string.
Implied severity = LOG_FATAL.
```

<a id="sym-1776765"></a>

## cef::logging::LogMessage::LogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 600 · prototype

```
cef::logging::LogMessage::LogMessage(const char * file,int line,LogSeverity severity,std::string * result)
```

Комментарий исходника

```
Used for DCHECK_EQ(), etc. Takes ownership of the given string.
```

<a id="sym-1776766"></a>

## cef::logging::LogMessage::LogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 605 · prototype

```
cef::logging::LogMessage::LogMessage(const LogMessage &)
```

Явное объявление · строки 605–605

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776767"></a>

## cef::logging::LogMessage::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 606 · prototype

```
LogMessage & cef::logging::LogMessage::operator =(const LogMessage &)
```

Явное объявление · строки 606–606

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776768"></a>

## cef::logging::LogMessage::~LogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 608 · prototype

```
cef::logging::LogMessage::~LogMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776769"></a>

## cef::logging::LogMessage::stream

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 610 · function

```
std::ostream & cef::logging::LogMessage::stream()
```

Границы Ctags · строки 610–610

```
610 Возвращает stream_
```

<a id="sym-1776770"></a>

## cef::logging::LogMessage::SaveLastError::SaveLastError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 628 · prototype

```
cef::logging::LogMessage::SaveLastError::SaveLastError()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776771"></a>

## cef::logging::LogMessage::SaveLastError::~SaveLastError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 629 · prototype

```
cef::logging::LogMessage::SaveLastError::~SaveLastError()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776772"></a>

## cef::logging::LogMessage::SaveLastError::get_error

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 631 · function

```
unsigned long cef::logging::LogMessage::SaveLastError::get_error() const
```

AST · строки 631–631

```
631 Возвращает last_error_
```

<a id="sym-1776773"></a>

## cef::logging::LogAtLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 643 · function

```
void cef::logging::LogAtLevel(int const log_level,std::string const & msg)
```

AST · строки 643–645

```
644 Операция — LogMessage(__FILE__, __LINE__, log_level).stream() << msg
```

<a id="sym-1776774"></a>

## cef::logging::LogMessageVoidify::LogMessageVoidify

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 652 · function

```
cef::logging::LogMessageVoidify::LogMessageVoidify()
```

AST · строки 652–652

```
652 Пустое тело функции.
```

<a id="sym-1776775"></a>

## cef::logging::LogMessageVoidify::operator &

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 655 · function

```
void cef::logging::LogMessageVoidify::operator &(std::ostream &)
```

AST · строки 655–655

```
655 Пустое тело функции.
```

<a id="sym-1776776"></a>

## cef::logging::GetLastSystemErrorCode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 666 · prototype

```
SystemErrorCode cef::logging::GetLastSystemErrorCode()
```

Комментарий исходника

```
Alias for ::GetLastError() on Windows and errno on POSIX. Avoids having to
pull in windows.h just for GetLastError() and DWORD.
```

<a id="sym-1776777"></a>

## cef::logging::SystemErrorCodeToString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 667 · prototype

```
std::string cef::logging::SystemErrorCodeToString(SystemErrorCode error_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776778"></a>

## cef::logging::Win32ErrorLogMessage::Win32ErrorLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 673 · prototype

```
cef::logging::Win32ErrorLogMessage::Win32ErrorLogMessage(const char * file,int line,LogSeverity severity,SystemErrorCode err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776779"></a>

## cef::logging::Win32ErrorLogMessage::Win32ErrorLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 678 · prototype

```
cef::logging::Win32ErrorLogMessage::Win32ErrorLogMessage(const Win32ErrorLogMessage &)
```

Явное объявление · строки 678–678

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776780"></a>

## cef::logging::Win32ErrorLogMessage::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 679 · prototype

```
Win32ErrorLogMessage & cef::logging::Win32ErrorLogMessage::operator =(const Win32ErrorLogMessage &)
```

Явное объявление · строки 679–679

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776781"></a>

## cef::logging::Win32ErrorLogMessage::~Win32ErrorLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 682 · prototype

```
cef::logging::Win32ErrorLogMessage::~Win32ErrorLogMessage()
```

Комментарий исходника

```
Appends the error message before destructing the encapsulated class.
```

<a id="sym-1776782"></a>

## cef::logging::Win32ErrorLogMessage::stream

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 684 · function

```
std::ostream & cef::logging::Win32ErrorLogMessage::stream()
```

Возвращает результат log_message_.stream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 684–684

```
684 Возвращает log_message_.stream()
```

<a id="sym-1776783"></a>

## cef::logging::ErrnoLogMessage::ErrnoLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 694 · prototype

```
cef::logging::ErrnoLogMessage::ErrnoLogMessage(const char * file,int line,LogSeverity severity,SystemErrorCode err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776784"></a>

## cef::logging::ErrnoLogMessage::ErrnoLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 699 · prototype

```
cef::logging::ErrnoLogMessage::ErrnoLogMessage(const ErrnoLogMessage &)
```

Явное объявление · строки 699–699

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776785"></a>

## cef::logging::ErrnoLogMessage::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 700 · prototype

```
ErrnoLogMessage & cef::logging::ErrnoLogMessage::operator =(const ErrnoLogMessage &)
```

Явное объявление · строки 700–700

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776786"></a>

## cef::logging::ErrnoLogMessage::~ErrnoLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 703 · prototype

```
cef::logging::ErrnoLogMessage::~ErrnoLogMessage()
```

Комментарий исходника

```
Appends the error message before destructing the encapsulated class.
```

<a id="sym-1776787"></a>

## cef::logging::ErrnoLogMessage::stream

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 705 · function

```
std::ostream & cef::logging::ErrnoLogMessage::stream()
```

Возвращает результат log_message_.stream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 705–705

```
705 Возвращает log_message_.stream()
```

<a id="sym-1776788"></a>

## operator <<

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 722 · prototype

```
std::ostream & operator <<(std::ostream & out,const wchar_t * wstr)
```

Комментарий исходника

```
These functions are provided as a convenience for logging, which is where we
use streams (it is against Google style to use streams in other places). It
is designed to allow you to emit non-ASCII Unicode strings to the log file,
which is normally ASCII. It is relatively slow, so try not to use it for
common cases. Non-ASCII characters will be converted to UTF-8 by these
operators.
```

<a id="sym-1776789"></a>

## operator <<

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 723 · function

```
std::ostream & operator <<(std::ostream & out,const std::wstring & wstr)
```

Границы Ctags · строки 723–725

```
724 Возвращает out << wstr.c_str()
```

<a id="sym-1776790"></a>

## operator <<

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 727 · prototype

```
std::ostream & operator <<(std::ostream & out,const char16_t * wstr)
```

[Разбор связанной реализации](symbols-1777.md#sym-1776791)

<a id="sym-1776791"></a>

## operator <<

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_logging.h, строка 729 · function

```
std::ostream & operator <<(std::ostream & out,const char16_t * wstr)
```

Границы Ctags · строки 729–731

```
730 Возвращает operator<<(out, reinterpret_cast<const wchar_t*>(wstr))
```

<a id="sym-1776792"></a>

## base::PlatformThreadRef::PlatformThreadRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_platform_thread.h, строка 70 · function

```
base::PlatformThreadRef::PlatformThreadRef()
```

AST · строки 70–70

```
70 Инициализирует — : id_(0)
70 Пустое тело функции.
```

<a id="sym-1776793"></a>

## base::PlatformThreadRef::PlatformThreadRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_platform_thread.h, строка 72 · function

```
base::PlatformThreadRef::PlatformThreadRef(RefType id)
```

AST · строки 72–72

```
72 Инициализирует — : id_(id)
72 Пустое тело функции.
```

<a id="sym-1776794"></a>

## base::PlatformThreadRef::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_platform_thread.h, строка 74 · function

```
bool base::PlatformThreadRef::operator ==(PlatformThreadRef other) const
```

Результат определяет оператор == для левого операнда id_ и правого операнда other.id_.

AST · строки 74–74

```
74 Возвращает id_ == other.id_
```

<a id="sym-1776795"></a>

## base::PlatformThreadRef::is_null

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_platform_thread.h, строка 76 · function

```
bool base::PlatformThreadRef::is_null() const
```

Результат определяет оператор == для левого операнда id_ и правого операнда 0.

AST · строки 76–76

```
76 Возвращает id_ == 0
```

<a id="sym-1776796"></a>

## base::PlatformThread::CurrentId

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_platform_thread.h, строка 92 · function

```
PlatformThreadId base::PlatformThread::CurrentId()
```

Возвращает результат cef_get_current_platform_thread_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает cef_get_current_platform_thread_id()
```

<a id="sym-1776797"></a>

## base::PlatformThread::CurrentRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_platform_thread.h, строка 100 · function

```
PlatformThreadRef base::PlatformThread::CurrentRef()
```

AST · строки 100–102

```
101 Возвращает PlatformThreadRef(cef_get_current_platform_thread_handle())
```

<a id="sym-1776798"></a>

## base::cef_subtle::RefCountedBase::HasOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 60 · function

```
bool base::cef_subtle::RefCountedBase::HasOneRef() const
```

Результат определяет оператор == для левого операнда ref_count_ и правого операнда 1.

AST · строки 60–60

```
60 Возвращает ref_count_ == 1
```

<a id="sym-1776799"></a>

## base::cef_subtle::RefCountedBase::HasAtLeastOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 61 · function

```
bool base::cef_subtle::RefCountedBase::HasAtLeastOneRef() const
```

Результат определяет оператор >= для левого операнда ref_count_ и правого операнда 1.

AST · строки 61–61

```
61 Возвращает ref_count_ >= 1
```

<a id="sym-1776800"></a>

## base::cef_subtle::RefCountedBase::RefCountedBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 64 · function

```
base::cef_subtle::RefCountedBase::RefCountedBase(StartRefCountFromZeroTag)
```

AST · строки 64–68

```
65 Ветка препроцессора — #if DCHECK_IS_ON()
66   Вызывает thread_checker_.DetachFromThread()
```

<a id="sym-1776801"></a>

## base::cef_subtle::RefCountedBase::RefCountedBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 70 · function

```
base::cef_subtle::RefCountedBase::RefCountedBase(StartRefCountFromOneTag)
```

AST · строки 70–75

```
70 Инициализирует — : ref_count_(1)
71 Ветка препроцессора — #if DCHECK_IS_ON()
72   Записывает в needs_adopt_ref_ значение true
73   Вызывает thread_checker_.DetachFromThread()
```

<a id="sym-1776802"></a>

## base::cef_subtle::RefCountedBase::RefCountedBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 77 · prototype

```
base::cef_subtle::RefCountedBase::RefCountedBase(const RefCountedBase &)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776803"></a>

## base::cef_subtle::RefCountedBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 78 · prototype

```
RefCountedBase & base::cef_subtle::RefCountedBase::operator =(const RefCountedBase &)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776804"></a>

## base::cef_subtle::RefCountedBase::~RefCountedBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 80 · function

```
base::cef_subtle::RefCountedBase::~RefCountedBase()
```

AST · строки 80–84

```
81 Ветка препроцессора — #if DCHECK_IS_ON()
82   Операция — DCHECK(in_dtor_) << "RefCounted object deleted without calling Release()"
```

<a id="sym-1776805"></a>

## base::cef_subtle::RefCountedBase::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 86 · function

```
void base::cef_subtle::RefCountedBase::AddRef() const
```

AST · строки 86–99

```
87 Ветка препроцессора — #if DCHECK_IS_ON()
88   Вызывает DCHECK(!in_dtor_)
89   Операция — DCHECK(!needs_adopt_ref_) << "This RefCounted object is created with non-zero reference count." << " The first reference to such a object has to be made by AdoptRef or" << " MakeRefCounted."
93   Если (ref_count_ >= 1)
94     Вызывает DCHECK(CalledOnValidThread())
98 Вызывает AddRefImpl()
```

<a id="sym-1776806"></a>

## base::cef_subtle::RefCountedBase::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 102 · function

```
bool base::cef_subtle::RefCountedBase::Release() const
```

AST · строки 102–120

```
103 Вызывает ReleaseImpl()
105 Ветка препроцессора — #if DCHECK_IS_ON()
106   Вызывает DCHECK(!in_dtor_)
107   Если (ref_count_ == 0)
108     Записывает в in_dtor_ значение true
111   Если (ref_count_ >= 1)
112     Вызывает DCHECK(CalledOnValidThread())
114   Если (ref_count_ == 1)
115     Вызывает thread_checker_.DetachFromThread()
119 Возвращает ref_count_ == 0
```

<a id="sym-1776807"></a>

## base::cef_subtle::RefCountedBase::IsOnValidThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 135 · function

```
bool base::cef_subtle::RefCountedBase::IsOnValidThread() const
```

AST · строки 135–141

```
136 Ветка препроцессора — #if DCHECK_IS_ON()
137   Возвращает ref_count_ <= 1 || CalledOnValidThread()
138   Ветка препроцессора — #else
139     Возвращает true
```

<a id="sym-1776808"></a>

## base::cef_subtle::RefCountedBase::Adopted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 147 · function

```
void base::cef_subtle::RefCountedBase::Adopted() const
```

AST · строки 147–152

```
148 Ветка препроцессора — #if DCHECK_IS_ON()
149   Вызывает DCHECK(needs_adopt_ref_)
150   Записывает в needs_adopt_ref_ значение false
```

<a id="sym-1776809"></a>

## base::cef_subtle::RefCountedBase::AddRefImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 155 · prototype

```
void base::cef_subtle::RefCountedBase::AddRefImpl() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771234) · [вариант 2](symbols-1775.md#sym-1774028) · [вариант 3](symbols-1777.md#sym-1776811)

Употребления имени в той же области · [строка 98](symbols-1772.md#sym-1771228) · [строка 98](symbols-1775.md#sym-1774022) · [строка 98](symbols-1777.md#sym-1776805)

<a id="sym-1776810"></a>

## base::cef_subtle::RefCountedBase::ReleaseImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 156 · prototype

```
void base::cef_subtle::RefCountedBase::ReleaseImpl() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771235) · [вариант 2](symbols-1775.md#sym-1774029) · [вариант 3](symbols-1777.md#sym-1776812)

Употребления имени в той же области · [строка 103](symbols-1772.md#sym-1771229) · [строка 103](symbols-1775.md#sym-1774023) · [строка 103](symbols-1777.md#sym-1776806)

<a id="sym-1776811"></a>

## base::cef_subtle::RefCountedBase::AddRefImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 158 · function

```
void base::cef_subtle::RefCountedBase::AddRefImpl() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_REF_COUNTED_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
#if defined(ARCH_CPU_64_BITS) → #else
```

AST · строки 158–158

```
158 Операция — ++ref_count_
```

<a id="sym-1776812"></a>

## base::cef_subtle::RefCountedBase::ReleaseImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 159 · function

```
void base::cef_subtle::RefCountedBase::ReleaseImpl() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_REF_COUNTED_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
#if defined(ARCH_CPU_64_BITS) → #else
```

AST · строки 159–159

```
159 Операция — --ref_count_
```

<a id="sym-1776813"></a>

## base::cef_subtle::RefCountedBase::CalledOnValidThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 163 · prototype

```
bool base::cef_subtle::RefCountedBase::CalledOnValidThread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1776814"></a>

## base::cef_subtle::RefCountedThreadSafeBase::HasOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 179 · prototype

```
bool base::cef_subtle::RefCountedThreadSafeBase::HasOneRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1776815"></a>

## base::cef_subtle::RefCountedThreadSafeBase::HasAtLeastOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 180 · prototype

```
bool base::cef_subtle::RefCountedThreadSafeBase::HasAtLeastOneRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1776816"></a>

## base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 183 · function

```
base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase(StartRefCountFromZeroTag)
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-1776817"></a>

## base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 184 · function

```
base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase(StartRefCountFromOneTag)
```

AST · строки 184–189

```
185 Инициализирует — : ref_count_(1)
186 Ветка препроцессора — #if DCHECK_IS_ON()
187   Записывает в needs_adopt_ref_ значение true
```

<a id="sym-1776818"></a>

## base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 191 · prototype

```
base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase(const RefCountedThreadSafeBase &)
```

Явное объявление · строки 191–191

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776819"></a>

## base::cef_subtle::RefCountedThreadSafeBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 192 · prototype

```
RefCountedThreadSafeBase & base::cef_subtle::RefCountedThreadSafeBase::operator =(const RefCountedThreadSafeBase &)
```

Явное объявление · строки 192–192

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776820"></a>

## base::cef_subtle::RefCountedThreadSafeBase::~RefCountedThreadSafeBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 195 · prototype

```
base::cef_subtle::RefCountedThreadSafeBase::~RefCountedThreadSafeBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776821"></a>

## base::cef_subtle::RefCountedThreadSafeBase::~RefCountedThreadSafeBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 197 · prototype

```
base::cef_subtle::RefCountedThreadSafeBase::~RefCountedThreadSafeBase()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776822"></a>

## base::cef_subtle::RefCountedThreadSafeBase::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 205 · function

```
bool base::cef_subtle::RefCountedThreadSafeBase::Release() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_REF_COUNTED_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
#if defined(ARCH_CPU_X86_FAMILY)
```

Возвращает результат ReleaseImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает ReleaseImpl()
```

<a id="sym-1776823"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 206 · function

```
void base::cef_subtle::RefCountedThreadSafeBase::AddRef() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_REF_COUNTED_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
#if defined(ARCH_CPU_X86_FAMILY)
```

Передаёт управление AddRefImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 206–206

```
206 Вызывает AddRefImpl()
```

<a id="sym-1776824"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 207 · function

```
void base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_REF_COUNTED_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
#if defined(ARCH_CPU_X86_FAMILY)
```

Передаёт управление AddRefWithCheckImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 207–207

```
207 Вызывает AddRefWithCheckImpl()
```

<a id="sym-1776825"></a>

## base::cef_subtle::RefCountedThreadSafeBase::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 210 · prototype

```
bool base::cef_subtle::RefCountedThreadSafeBase::Release() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771245) · [вариант 2](symbols-1775.md#sym-1774039) · [вариант 3](symbols-1777.md#sym-1776822)

Комментарий исходника

```
Returns true if the object should self-delete.
```

<a id="sym-1776826"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 211 · prototype

```
void base::cef_subtle::RefCountedThreadSafeBase::AddRef() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771246) · [вариант 2](symbols-1775.md#sym-1774040) · [вариант 3](symbols-1777.md#sym-1776823)

<a id="sym-1776827"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 212 · prototype

```
void base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771247) · [вариант 2](symbols-1775.md#sym-1774041) · [вариант 3](symbols-1777.md#sym-1776824)

<a id="sym-1776828"></a>

## base::cef_subtle::RefCountedThreadSafeBase::Adopted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 219 · function

```
void base::cef_subtle::RefCountedThreadSafeBase::Adopted() const
```

AST · строки 219–224

```
220 Ветка препроцессора — #if DCHECK_IS_ON()
221   Вызывает DCHECK(needs_adopt_ref_)
222   Записывает в needs_adopt_ref_ значение false
```

<a id="sym-1776829"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRefImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 226 · function

```
ALWAYS_INLINE void base::cef_subtle::RefCountedThreadSafeBase::AddRefImpl() const
```

AST · строки 226–235

```
227 Ветка препроцессора — #if DCHECK_IS_ON()
228   Вызывает DCHECK(!in_dtor_)
229   Операция — DCHECK(!needs_adopt_ref_) << "This RefCounted object is created with non-zero reference count." << " The first reference to such a object has to be made by AdoptRef or" << " MakeRefCounted."
234 Вызывает ref_count_.Increment()
```

<a id="sym-1776830"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheckImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 237 · function

```
ALWAYS_INLINE void base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheckImpl() const
```

AST · строки 237–246

```
238 Ветка препроцессора — #if DCHECK_IS_ON()
239   Вызывает DCHECK(!in_dtor_)
240   Операция — DCHECK(!needs_adopt_ref_) << "This RefCounted object is created with non-zero reference count." << " The first reference to such a object has to be made by AdoptRef or" << " MakeRefCounted."
245 Вызывает CHECK(ref_count_.Increment() > 0)
```

<a id="sym-1776831"></a>

## base::cef_subtle::RefCountedThreadSafeBase::ReleaseImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 248 · function

```
ALWAYS_INLINE bool base::cef_subtle::RefCountedThreadSafeBase::ReleaseImpl() const
```

AST · строки 248–260

```
249 Ветка препроцессора — #if DCHECK_IS_ON()
250   Вызывает DCHECK(!in_dtor_)
251   Вызывает DCHECK(!ref_count_.IsZero())
253 Если (!ref_count_.Decrement())
254   Ветка препроцессора — #if DCHECK_IS_ON()
255     Записывает в in_dtor_ значение true
257   Возвращает true
259 Возвращает false
```

<a id="sym-1776832"></a>

## base::cef_subtle::ScopedAllowCrossThreadRefCountAccess::ScopedAllowCrossThreadRefCountAccess

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 282 · prototype

```
base::cef_subtle::ScopedAllowCrossThreadRefCountAccess::ScopedAllowCrossThreadRefCountAccess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776833"></a>

## base::cef_subtle::ScopedAllowCrossThreadRefCountAccess::~ScopedAllowCrossThreadRefCountAccess

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 283 · prototype

```
base::cef_subtle::ScopedAllowCrossThreadRefCountAccess::~ScopedAllowCrossThreadRefCountAccess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776834"></a>

## base::DefaultRefCountedTraits::Destruct

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 328 · function

```
void base::DefaultRefCountedTraits::Destruct(const T * x)
```

AST · строки 328–330

```
329 Вызывает RefCounted<T, DefaultRefCountedTraits>::DeleteInternal(x)
```

<a id="sym-1776835"></a>

## base::RefCounted::RefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 367 · function

```
base::RefCounted::RefCounted()
```

AST · строки 367–367

```
367 Инициализирует — : cef_subtle::RefCountedBase(T::kRefCountPreference)
367 Пустое тело функции.
```

<a id="sym-1776836"></a>

## base::RefCounted::RefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 369 · prototype

```
base::RefCounted::RefCounted(const RefCounted &)
```

Явное объявление · строки 369–369

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776837"></a>

## base::RefCounted::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 370 · prototype

```
RefCounted & base::RefCounted::operator =(const RefCounted &)
```

Явное объявление · строки 370–370

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776838"></a>

## base::RefCounted::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 372 · function

```
void base::RefCounted::AddRef() const
```

Передаёт управление cef_subtle::RefCountedBase::AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 372–372

```
372 Вызывает cef_subtle::RefCountedBase::AddRef()
```

<a id="sym-1776839"></a>

## base::RefCounted::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 374 · function

```
void base::RefCounted::Release() const
```

AST · строки 374–383

```
375 Если (cef_subtle::RefCountedBase::Release())
379   Вызывает ANALYZER_SKIP_THIS_PATH()
381   Вызывает Traits::Destruct(static_cast<const T*>(this))
```

<a id="sym-1776840"></a>

## base::RefCounted::~RefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 386 · prototype

```
base::RefCounted::~RefCounted()
```

Явное объявление · строки 386–386

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776841"></a>

## base::RefCounted::DeleteInternal

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 391 · function

```
void base::RefCounted::DeleteInternal(const U * x)
```

AST · строки 391–393

```
392 Операция — delete x
```

<a id="sym-1776842"></a>

## base::DefaultRefCountedThreadSafeTraits::Destruct

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 406 · function

```
void base::DefaultRefCountedThreadSafeTraits::Destruct(const T * x)
```

AST · строки 406–412

```
410 Вызывает RefCountedThreadSafe<T, DefaultRefCountedThreadSafeTraits>::DeleteInternal( x)
```

<a id="sym-1776843"></a>

## base::RefCountedThreadSafe::RefCountedThreadSafe

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 441 · function

```
base::RefCountedThreadSafe::RefCountedThreadSafe()
```

AST · строки 441–442

```
442 Инициализирует — : cef_subtle::RefCountedThreadSafeBase(T::kRefCountPreference)
442 Пустое тело функции.
```

<a id="sym-1776844"></a>

## base::RefCountedThreadSafe::RefCountedThreadSafe

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 444 · prototype

```
base::RefCountedThreadSafe::RefCountedThreadSafe(const RefCountedThreadSafe &)
```

Явное объявление · строки 444–444

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776845"></a>

## base::RefCountedThreadSafe::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 445 · prototype

```
RefCountedThreadSafe & base::RefCountedThreadSafe::operator =(const RefCountedThreadSafe &)
```

Явное объявление · строки 445–445

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776846"></a>

## base::RefCountedThreadSafe::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 447 · function

```
void base::RefCountedThreadSafe::AddRef() const
```

Передаёт управление AddRefImpl с аргументами T::kRefCountPreference. Сам вызов записан как отдельная инструкция.

AST · строки 447–447

```
447 Вызывает AddRefImpl(T::kRefCountPreference)
```

<a id="sym-1776847"></a>

## base::RefCountedThreadSafe::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 449 · function

```
void base::RefCountedThreadSafe::Release() const
```

AST · строки 449–454

```
450 Если (cef_subtle::RefCountedThreadSafeBase::Release())
451   Вызывает ANALYZER_SKIP_THIS_PATH()
452   Вызывает Traits::Destruct(static_cast<const T*>(this))
```

<a id="sym-1776848"></a>

## base::RefCountedThreadSafe::~RefCountedThreadSafe

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 457 · prototype

```
base::RefCountedThreadSafe::~RefCountedThreadSafe()
```

Явное объявление · строки 457–457

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776849"></a>

## base::RefCountedThreadSafe::DeleteInternal

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 462 · function

```
void base::RefCountedThreadSafe::DeleteInternal(const U * x)
```

AST · строки 462–464

```
463 Операция — delete x
```

<a id="sym-1776850"></a>

## base::RefCountedThreadSafe::AddRefImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 466 · function

```
void base::RefCountedThreadSafe::AddRefImpl(cef_subtle::StartRefCountFromZeroTag) const
```

Передаёт управление cef_subtle::RefCountedThreadSafeBase::AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 466–468

```
467 Вызывает cef_subtle::RefCountedThreadSafeBase::AddRef()
```

<a id="sym-1776851"></a>

## base::RefCountedThreadSafe::AddRefImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 470 · function

```
void base::RefCountedThreadSafe::AddRefImpl(cef_subtle::StartRefCountFromOneTag) const
```

Передаёт управление cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 470–472

```
471 Вызывает cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck()
```

<a id="sym-1776852"></a>

## base::RefCountedData::RefCountedData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 483 · function

```
base::RefCountedData::RefCountedData()
```

AST · строки 483–483

```
483 Инициализирует — : data()
483 Пустое тело функции.
```

<a id="sym-1776853"></a>

## base::RefCountedData::RefCountedData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 484 · function

```
base::RefCountedData::RefCountedData(const T & in_value)
```

AST · строки 484–484

```
484 Инициализирует — : data(in_value)
484 Пустое тело функции.
```

<a id="sym-1776854"></a>

## base::RefCountedData::RefCountedData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 485 · function

```
base::RefCountedData::RefCountedData(T && in_value)
```

AST · строки 485–485

```
485 Инициализирует — : data(std::move(in_value))
485 Пустое тело функции.
```

<a id="sym-1776855"></a>

## base::RefCountedData::RefCountedData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 487 · function

```
base::RefCountedData::RefCountedData(std::in_place_t,Args &&...args)
```

AST · строки 487–488

```
488 Инициализирует — : data(std::forward<Args>(args)...)
488 Пустое тело функции.
```

<a id="sym-1776856"></a>

## base::RefCountedData::~RefCountedData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 494 · prototype

```
base::RefCountedData::~RefCountedData()
```

Явное объявление · строки 494–494

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776857"></a>

## base::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 498 · function

```
bool base::operator ==(const RefCountedData<T> & lhs,const RefCountedData<T> & rhs)
```

Результат определяет оператор == для левого операнда lhs.data и правого операнда rhs.data.

AST · строки 498–500

```
499 Возвращает lhs.data == rhs.data
```

<a id="sym-1776858"></a>

## base::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_ref_counted.h, строка 503 · function

```
bool base::operator !=(const RefCountedData<T> & lhs,const RefCountedData<T> & rhs)
```

AST · строки 503–505

```
504 Возвращает !(lhs == rhs)
```

<a id="sym-1776859"></a>

## base::AdoptRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 64 · prototype

```
scoped_refptr<T> base::AdoptRef(T * t)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771286) · [вариант 2](symbols-1775.md#sym-1774080) · [вариант 3](symbols-1777.md#sym-1776863)

<a id="sym-1776860"></a>

## base::cef_subtle::IsRefCountPreferenceOverridden

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 79 · function

```
bool base::cef_subtle::IsRefCountPreferenceOverridden(const T *,const RefCounted<U,V> *)
```

AST · строки 79–83

```
81 Возвращает !std::is_same<std::decay_t<decltype(T::kRefCountPreference)>, std::decay_t<decltype(U::kRefCountPreference)>>::value
```

<a id="sym-1776861"></a>

## base::cef_subtle::IsRefCountPreferenceOverridden

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 86 · function

```
bool base::cef_subtle::IsRefCountPreferenceOverridden(const T *,const RefCountedThreadSafe<U,V> *)
```

AST · строки 86–91

```
89 Возвращает !std::is_same<std::decay_t<decltype(T::kRefCountPreference)>, std::decay_t<decltype(U::kRefCountPreference)>>::value
```

<a id="sym-1776862"></a>

## base::cef_subtle::IsRefCountPreferenceOverridden

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 93 · function

```
bool base::cef_subtle::IsRefCountPreferenceOverridden(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–95

```
94 Возвращает false
```

<a id="sym-1776863"></a>

## base::AdoptRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 103 · function

```
scoped_refptr<T> base::AdoptRef(T * obj)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_SCOPED_REFPTR_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
```

AST · строки 103–112

```
104 Операция — using Tag = std::decay_t<decltype(T::kRefCountPreference)>;
105 Операция — static_assert(std::is_same<cef_subtle::StartRefCountFromOneTag, Tag>::value, "Use AdoptRef only if the reference count starts from one.");
108 Вызывает DCHECK(obj)
109 Вызывает DCHECK(obj->HasOneRef())
110 Вызывает obj->Adopted()
111 Возвращает scoped_refptr<T>(obj, cef_subtle::kAdoptRefTag)
```

<a id="sym-1776864"></a>

## base::cef_subtle::AdoptRefIfNeeded

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 117 · function

```
scoped_refptr<T> base::cef_subtle::AdoptRefIfNeeded(T * obj,StartRefCountFromZeroTag)
```

AST · строки 117–119

```
118 Возвращает scoped_refptr<T>(obj)
```

<a id="sym-1776865"></a>

## base::cef_subtle::AdoptRefIfNeeded

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 122 · function

```
scoped_refptr<T> base::cef_subtle::AdoptRefIfNeeded(T * obj,StartRefCountFromOneTag)
```

Возвращает результат AdoptRef с аргументами obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–124

```
123 Возвращает AdoptRef(obj)
```

<a id="sym-1776866"></a>

## base::MakeRefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 131 · function

```
scoped_refptr<T> base::MakeRefCounted(Args &&...args)
```

AST · строки 131–134

```
132 Объявляет — T* obj = new T(std::forward<Args>(args)...);
133 Возвращает cef_subtle::AdoptRefIfNeeded(obj, T::kRefCountPreference)
```

<a id="sym-1776867"></a>

## base::WrapRefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 139 · function

```
scoped_refptr<T> base::WrapRefCounted(T * t)
```

AST · строки 139–141

```
140 Возвращает scoped_refptr<T>(t)
```

<a id="sym-1776868"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 220 · prototype

```
scoped_refptr::scoped_refptr()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776869"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 223 · function

```
scoped_refptr::scoped_refptr(std::nullptr_t)
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1776870"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 231 · function

```
scoped_refptr::scoped_refptr(T * p)
```

AST · строки 231–235

```
231 Инициализирует — : ptr_(p)
232 Если (ptr_)
233   Вызывает AddRef(ptr_)
```

<a id="sym-1776871"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 239 · function

```
scoped_refptr::scoped_refptr(const scoped_refptr & r)
```

AST · строки 239–239

```
239 Инициализирует — : scoped_refptr(r.ptr_)
239 Пустое тело функции.
```

<a id="sym-1776872"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 245 · function

```
scoped_refptr::scoped_refptr(const scoped_refptr<U> & r)
```

AST · строки 245–245

```
245 Инициализирует — : scoped_refptr(r.ptr_)
245 Пустое тело функции.
```

<a id="sym-1776873"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 249 · function

```
scoped_refptr::scoped_refptr(scoped_refptr && r)
```

AST · строки 249–249

```
249 Инициализирует — : ptr_(r.ptr_)
249 Записывает в r.ptr_ значение nullptr
```

<a id="sym-1776874"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 255 · function

```
scoped_refptr::scoped_refptr(scoped_refptr<U> && r)
```

AST · строки 255–257

```
255 Инициализирует — : ptr_(r.ptr_)
256 Записывает в r.ptr_ значение nullptr
```

<a id="sym-1776875"></a>

## scoped_refptr::~scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 259 · function

```
scoped_refptr::~scoped_refptr()
```

AST · строки 259–268

```
260 Операция — static_assert(!base::cef_subtle::IsRefCountPreferenceOverridden( static_cast<T*>(nullptr), static_cast<T*>(nullptr)), "It's unsafe to override the ref count preference." " Please remove REQUIRE_ADOPTION_FOR_REFCOUNTED_TYPE" " from subclasses.");
265 Если (ptr_)
266   Вызывает Release(ptr_)
```

<a id="sym-1776876"></a>

## scoped_refptr::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 270 · function

```
T * scoped_refptr::get() const
```

AST · строки 270–270

```
270 Возвращает ptr_
```

<a id="sym-1776877"></a>

## scoped_refptr::operator *

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 272 · function

```
T & scoped_refptr::operator *() const
```

Границы Ctags · строки 272–275

```
273 Вызывает DCHECK(ptr_)
274 Возвращает *ptr_
```

<a id="sym-1776878"></a>

## scoped_refptr::operator ->

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 277 · function

```
T * scoped_refptr::operator ->() const
```

AST · строки 277–280

```
278 Вызывает DCHECK(ptr_)
279 Возвращает ptr_
```

<a id="sym-1776879"></a>

## scoped_refptr::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 282 · function

```
scoped_refptr & scoped_refptr::operator =(std::nullptr_t)
```

Границы Ctags · строки 282–285

```
283 Вызывает reset()
284 Возвращает *this
```

<a id="sym-1776880"></a>

## scoped_refptr::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 287 · function

```
scoped_refptr & scoped_refptr::operator =(T * p)
```

Границы Ctags · строки 287–287

```
287 Возвращает *this = scoped_refptr(p)
```

<a id="sym-1776881"></a>

## scoped_refptr::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 290 · function

```
scoped_refptr & scoped_refptr::operator =(scoped_refptr r)
```

Границы Ctags · строки 290–293

```
291 Вызывает swap(r)
292 Возвращает *this
```

<a id="sym-1776882"></a>

## scoped_refptr::reset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 297 · function

```
void scoped_refptr::reset()
```

AST · строки 297–297

```
297 Вызывает scoped_refptr().swap(*this)
```

<a id="sym-1776883"></a>

## scoped_refptr::release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 301 · prototype

```
T * scoped_refptr::release()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771315) · [вариант 2](symbols-1775.md#sym-1774109) · [вариант 3](symbols-1777.md#sym-1776892)

Комментарий исходника

```
Returns the owned pointer (if any), releasing ownership to the caller. The
caller is responsible for managing the lifetime of the reference.
```

<a id="sym-1776884"></a>

## scoped_refptr::swap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 303 · function

```
void scoped_refptr::swap(scoped_refptr & r)
```

Передаёт управление std::swap с аргументами ptr_, r.ptr_. Сам вызов записан как отдельная инструкция.

AST · строки 303–303

```
303 Вызывает std::swap(ptr_, r.ptr_)
```

<a id="sym-1776885"></a>

## scoped_refptr::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 305 · function

```
scoped_refptr::operator bool() const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда nullptr.

Границы Ctags · строки 305–305

```
305 Возвращает ptr_ != nullptr
```

<a id="sym-1776886"></a>

## scoped_refptr::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 308 · function

```
bool scoped_refptr::operator ==(const scoped_refptr<U> & rhs) const
```

AST · строки 308–310

```
309 Возвращает ptr_ == rhs.get()
```

<a id="sym-1776887"></a>

## scoped_refptr::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 313 · function

```
bool scoped_refptr::operator !=(const scoped_refptr<U> & rhs) const
```

AST · строки 313–315

```
314 Возвращает !operator==(rhs)
```

<a id="sym-1776888"></a>

## scoped_refptr::operator <

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 318 · function

```
bool scoped_refptr::operator <(const scoped_refptr<U> & rhs) const
```

AST · строки 318–320

```
319 Возвращает ptr_ < rhs.get()
```

<a id="sym-1776889"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 335 · function

```
scoped_refptr::scoped_refptr(T * p,base::cef_subtle::AdoptRefTag)
```

AST · строки 335–335

```
335 Инициализирует — : ptr_(p)
335 Пустое тело функции.
```

<a id="sym-1776890"></a>

## scoped_refptr::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 345 · prototype

```
void scoped_refptr::AddRef(T * ptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771316) · [вариант 2](symbols-1775.md#sym-1774110) · [вариант 3](symbols-1777.md#sym-1776893)

Комментарий исходника

```
Non-inline helpers to allow:
class Opaque;
extern template class scoped_refptr<Opaque>;
Otherwise the compiler will complain that Opaque is an incomplete type.
```

<a id="sym-1776891"></a>

## scoped_refptr::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 346 · prototype

```
void scoped_refptr::Release(T * ptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771317) · [вариант 2](symbols-1775.md#sym-1774111) · [вариант 3](symbols-1777.md#sym-1776894)

Употребления имени в той же области · [строка 266](symbols-1772.md#sym-1771298) · [строка 266](symbols-1775.md#sym-1774092) · [строка 266](symbols-1777.md#sym-1776875)

<a id="sym-1776892"></a>

## scoped_refptr::release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 350 · function

```
T * scoped_refptr::release()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_SCOPED_REFPTR_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
```

AST · строки 350–354

```
351 Объявляет — T* ptr = ptr_;
352 Записывает в ptr_ значение nullptr
353 Возвращает ptr
```

<a id="sym-1776893"></a>

## scoped_refptr::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 358 · function

```
void scoped_refptr::AddRef(T * ptr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_SCOPED_REFPTR_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
```

Передаёт управление ptr->AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 358–360

```
359 Вызывает ptr->AddRef()
```

<a id="sym-1776894"></a>

## scoped_refptr::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 364 · function

```
void scoped_refptr::Release(T * ptr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_SCOPED_REFPTR_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
```

Передаёт управление ptr->Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 364–366

```
365 Вызывает ptr->Release()
```

<a id="sym-1776895"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 369 · function

```
bool operator ==(const scoped_refptr<T> & lhs,const U * rhs)
```

AST · строки 369–371

```
370 Возвращает lhs.get() == rhs
```

<a id="sym-1776896"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 374 · function

```
bool operator ==(const T * lhs,const scoped_refptr<U> & rhs)
```

AST · строки 374–376

```
375 Возвращает lhs == rhs.get()
```

<a id="sym-1776897"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 379 · function

```
bool operator ==(const scoped_refptr<T> & lhs,std::nullptr_t null)
```

AST · строки 379–381

```
380 Возвращает !static_cast<bool>(lhs)
```

<a id="sym-1776898"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 384 · function

```
bool operator ==(std::nullptr_t null,const scoped_refptr<T> & rhs)
```

AST · строки 384–386

```
385 Возвращает !static_cast<bool>(rhs)
```

<a id="sym-1776899"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 389 · function

```
bool operator !=(const scoped_refptr<T> & lhs,const U * rhs)
```

AST · строки 389–391

```
390 Возвращает !operator==(lhs, rhs)
```

<a id="sym-1776900"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 394 · function

```
bool operator !=(const T * lhs,const scoped_refptr<U> & rhs)
```

AST · строки 394–396

```
395 Возвращает !operator==(lhs, rhs)
```

<a id="sym-1776901"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 399 · function

```
bool operator !=(const scoped_refptr<T> & lhs,std::nullptr_t null)
```

AST · строки 399–401

```
400 Возвращает !operator==(lhs, null)
```

<a id="sym-1776902"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 404 · function

```
bool operator !=(std::nullptr_t null,const scoped_refptr<T> & rhs)
```

AST · строки 404–406

```
405 Возвращает !operator==(null, rhs)
```

<a id="sym-1776903"></a>

## operator <<

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 409 · function

```
std::ostream & operator <<(std::ostream & out,const scoped_refptr<T> & p)
```

Границы Ctags · строки 409–411

```
410 Возвращает out << p.get()
```

<a id="sym-1776904"></a>

## swap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_scoped_refptr.h, строка 414 · function

```
void swap(scoped_refptr<T> & lhs,scoped_refptr<T> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 414–416

```
415 Вызывает lhs.swap(rhs)
```

<a id="sym-1776905"></a>

## base::cef_internal::ThreadCheckerDoNothing::CalledOnValidThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_thread_checker.h, строка 70 · function

```
bool base::cef_internal::ThreadCheckerDoNothing::CalledOnValidThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-1776906"></a>

## base::cef_internal::ThreadCheckerDoNothing::DetachFromThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_thread_checker.h, строка 72 · function

```
void base::cef_internal::ThreadCheckerDoNothing::DetachFromThread()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1776907"></a>

## cef_trace_event::CefTraceEndOnScopeClose::CefTraceEndOnScopeClose

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_trace_event.h, строка 369 · function

```
cef_trace_event::CefTraceEndOnScopeClose::CefTraceEndOnScopeClose(const char * category,const char * name)
```

AST · строки 369–370

```
370 Инициализирует — : category_(category), name_(name)
370 Пустое тело функции.
```

<a id="sym-1776908"></a>

## cef_trace_event::CefTraceEndOnScopeClose::~CefTraceEndOnScopeClose

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_trace_event.h, строка 371 · function

```
cef_trace_event::CefTraceEndOnScopeClose::~CefTraceEndOnScopeClose()
```

Передаёт управление cef_trace_event_end с аргументами category_, name_, NULL, 0, NULL, 0. Сам вызов записан как отдельная инструкция.

AST · строки 371–373

```
372 Вызывает cef_trace_event_end(category_, name_, NULL, 0, NULL, 0)
```

<a id="sym-1776909"></a>

## base::DispatchToMethodImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_tuple.h, строка 89 · function

```
void base::DispatchToMethodImpl(const ObjT & obj,Method method,Tuple && args,std::index_sequence<Ns...>)
```

AST с фрагментами · строки 89–94

```
93 Вызывает (obj->*method)(std::get<Ns>(std::forward<Tuple>(args))...)
```

<a id="sym-1776910"></a>

## base::DispatchToMethod

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_tuple.h, строка 97 · function

```
void base::DispatchToMethod(const ObjT & obj,Method method,Tuple && args)
```

AST · строки 97–101

```
98 Объявляет — constexpr size_t size = std::tuple_size<std::decay_t<Tuple>>::value;
99 Вызывает DispatchToMethodImpl(obj, method, std::forward<Tuple>(args), std::make_index_sequence<size>())
```

<a id="sym-1776911"></a>

## base::DispatchToFunctionImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_tuple.h, строка 106 · function

```
void base::DispatchToFunctionImpl(Function function,Tuple && args,std::index_sequence<Ns...>)
```

AST · строки 106–110

```
109 Вызывает (*function)(std::get<Ns>(std::forward<Tuple>(args))...)
```

<a id="sym-1776912"></a>

## base::DispatchToFunction

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_tuple.h, строка 113 · function

```
void base::DispatchToFunction(Function function,Tuple && args)
```

AST · строки 113–117

```
114 Объявляет — constexpr size_t size = std::tuple_size<std::decay_t<Tuple>>::value;
115 Вызывает DispatchToFunctionImpl(function, std::forward<Tuple>(args), std::make_index_sequence<size>())
```

<a id="sym-1776913"></a>

## base::DispatchToMethodImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_tuple.h, строка 127 · function

```
void base::DispatchToMethodImpl(const ObjT & obj,Method method,InTuple && in,OutTuple * out,std::index_sequence<InNs...>,std::index_sequence<OutNs...>)
```

AST с фрагментами · строки 127–135

```
133 Вызывает (obj->*method)(std::get<InNs>(std::forward<InTuple>(in))..., &std::get<OutNs>(*out)...)
```

<a id="sym-1776914"></a>

## base::DispatchToMethod

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_tuple.h, строка 138 · function

```
void base::DispatchToMethod(const ObjT & obj,Method method,InTuple && in,OutTuple * out)
```

AST · строки 138–147

```
142 Объявляет — constexpr size_t in_size = std::tuple_size<std::decay_t<InTuple>>::value;
143 Объявляет — constexpr size_t out_size = std::tuple_size<OutTuple>::value;
144 Вызывает DispatchToMethodImpl(obj, method, std::forward<InTuple>(in), out, std::make_index_sequence<in_size>(), std::make_index_sequence<out_size>())
```

<a id="sym-1776915"></a>

## base::cef_internal::WeakReference::Flag::Flag

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 136 · prototype

```
base::cef_internal::WeakReference::Flag::Flag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776916"></a>

## base::cef_internal::WeakReference::Flag::Invalidate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 138 · prototype

```
void base::cef_internal::WeakReference::Flag::Invalidate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776917"></a>

## base::cef_internal::WeakReference::Flag::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 139 · prototype

```
bool base::cef_internal::WeakReference::Flag::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1776918"></a>

## base::cef_internal::WeakReference::Flag::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 141 · prototype

```
bool base::cef_internal::WeakReference::Flag::MaybeValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1776919"></a>

## base::cef_internal::WeakReference::Flag::DetachFromThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 143 · prototype

```
void base::cef_internal::WeakReference::Flag::DetachFromThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776920"></a>

## base::cef_internal::WeakReference::Flag::~Flag

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 148 · prototype

```
base::cef_internal::WeakReference::Flag::~Flag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776921"></a>

## base::cef_internal::WeakReference::WeakReference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 154 · prototype

```
base::cef_internal::WeakReference::WeakReference()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776922"></a>

## base::cef_internal::WeakReference::WeakReference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 155 · prototype

```
base::cef_internal::WeakReference::WeakReference(const scoped_refptr<Flag> & flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776923"></a>

## base::cef_internal::WeakReference::~WeakReference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 156 · prototype

```
base::cef_internal::WeakReference::~WeakReference()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776924"></a>

## base::cef_internal::WeakReference::WeakReference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 158 · prototype

```
base::cef_internal::WeakReference::WeakReference(WeakReference && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776925"></a>

## base::cef_internal::WeakReference::WeakReference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 159 · prototype

```
base::cef_internal::WeakReference::WeakReference(const WeakReference & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776926"></a>

## base::cef_internal::WeakReference::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 160 · prototype

```
WeakReference & base::cef_internal::WeakReference::operator =(WeakReference && other)
```

Явное объявление · строки 160–160

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1776927"></a>

## base::cef_internal::WeakReference::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 161 · prototype

```
WeakReference & base::cef_internal::WeakReference::operator =(const WeakReference & other)
```

Явное объявление · строки 161–161

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1776928"></a>

## base::cef_internal::WeakReference::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 163 · prototype

```
bool base::cef_internal::WeakReference::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1776929"></a>

## base::cef_internal::WeakReference::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 164 · prototype

```
bool base::cef_internal::WeakReference::MaybeValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1776930"></a>

## base::cef_internal::WeakReferenceOwner::WeakReferenceOwner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 172 · prototype

```
base::cef_internal::WeakReferenceOwner::WeakReferenceOwner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776931"></a>

## base::cef_internal::WeakReferenceOwner::~WeakReferenceOwner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 173 · prototype

```
base::cef_internal::WeakReferenceOwner::~WeakReferenceOwner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776932"></a>

## base::cef_internal::WeakReferenceOwner::GetRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 175 · prototype

```
WeakReference base::cef_internal::WeakReferenceOwner::GetRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1776933"></a>

## base::cef_internal::WeakReferenceOwner::HasRefs

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 177 · function

```
bool base::cef_internal::WeakReferenceOwner::HasRefs() const
```

AST · строки 177–177

```
177 Возвращает !flag_->HasOneRef()
```

<a id="sym-1776934"></a>

## base::cef_internal::WeakReferenceOwner::Invalidate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 179 · prototype

```
void base::cef_internal::WeakReferenceOwner::Invalidate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776935"></a>

## base::cef_internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 191 · prototype

```
base::cef_internal::WeakPtrBase::WeakPtrBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776936"></a>

## base::cef_internal::WeakPtrBase::~WeakPtrBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 192 · prototype

```
base::cef_internal::WeakPtrBase::~WeakPtrBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776937"></a>

## base::cef_internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 194 · prototype

```
base::cef_internal::WeakPtrBase::WeakPtrBase(const WeakPtrBase & other)
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776938"></a>

## base::cef_internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 195 · prototype

```
base::cef_internal::WeakPtrBase::WeakPtrBase(WeakPtrBase && other)
```

Явное объявление · строки 195–195

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776939"></a>

## base::cef_internal::WeakPtrBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 196 · prototype

```
WeakPtrBase & base::cef_internal::WeakPtrBase::operator =(const WeakPtrBase & other)
```

Явное объявление · строки 196–196

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1776940"></a>

## base::cef_internal::WeakPtrBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 197 · prototype

```
WeakPtrBase & base::cef_internal::WeakPtrBase::operator =(WeakPtrBase && other)
```

Явное объявление · строки 197–197

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1776941"></a>

## base::cef_internal::WeakPtrBase::reset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 199 · function

```
void base::cef_internal::WeakPtrBase::reset()
```

AST · строки 199–202

```
200 Записывает в ref_ значение cef_internal::WeakReference()
201 Записывает в ptr_ значение 0
```

<a id="sym-1776942"></a>

## base::cef_internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 205 · prototype

```
base::cef_internal::WeakPtrBase::WeakPtrBase(const WeakReference & ref,uintptr_t ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776943"></a>

## base::cef_internal::SupportsWeakPtrBase::StaticAsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 226 · function

```
WeakPtr<Derived> base::cef_internal::SupportsWeakPtrBase::StaticAsWeakPtr(Derived * t)
```

AST · строки 226–231

```
227 Операция — static_assert( std::is_base_of<cef_internal::SupportsWeakPtrBase, Derived>::value, "AsWeakPtr argument must inherit from SupportsWeakPtr");
230 Возвращает AsWeakPtrImpl<Derived>(t)
```

<a id="sym-1776944"></a>

## base::cef_internal::SupportsWeakPtrBase::AsWeakPtrImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 238 · function

```
WeakPtr<Derived> base::cef_internal::SupportsWeakPtrBase::AsWeakPtrImpl(SupportsWeakPtr<Base> * t)
```

AST · строки 238–242

```
239 Объявляет — WeakPtr<Base> ptr = t->AsWeakPtr();
240 Возвращает WeakPtr<Derived>( ptr.ref_, static_cast<Derived*>(reinterpret_cast<Base*>(ptr.ptr_)))
```

<a id="sym-1776945"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 269 · prototype

```
base::WeakPtr::WeakPtr()
```

Явное объявление · строки 269–269

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776946"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 270 · function

```
base::WeakPtr::WeakPtr(std::nullptr_t)
```

AST · строки 270–270

```
270 Пустое тело функции.
```

<a id="sym-1776947"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 277 · function

```
base::WeakPtr::WeakPtr(const WeakPtr<U> & other)
```

AST · строки 277–282

```
277 Инициализирует — : WeakPtrBase(other)
280 Объявляет — T* t = reinterpret_cast<U*>(other.ptr_);
281 Записывает в ptr_ значение reinterpret_cast<uintptr_t>(t)
```

<a id="sym-1776948"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 284 · function

```
base::WeakPtr::WeakPtr(WeakPtr<U> && other)
```

AST · строки 284–289

```
284 Инициализирует — : WeakPtrBase(std::move(other))
287 Объявляет — T* t = reinterpret_cast<U*>(other.ptr_);
288 Записывает в ptr_ значение reinterpret_cast<uintptr_t>(t)
```

<a id="sym-1776949"></a>

## base::WeakPtr::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 291 · function

```
T * base::WeakPtr::get() const
```

AST · строки 291–293

```
292 Возвращает ref_.IsValid() ? reinterpret_cast<T*>(ptr_) : nullptr
```

<a id="sym-1776950"></a>

## base::WeakPtr::operator *

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 295 · function

```
T & base::WeakPtr::operator *() const
```

Границы Ctags · строки 295–298

```
296 Вызывает CHECK(ref_.IsValid())
297 Возвращает *get()
```

<a id="sym-1776951"></a>

## base::WeakPtr::operator ->

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 299 · function

```
T * base::WeakPtr::operator ->() const
```

AST · строки 299–302

```
300 Вызывает CHECK(ref_.IsValid())
301 Возвращает get()
```

<a id="sym-1776952"></a>

## base::WeakPtr::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 307 · function

```
base::WeakPtr::operator bool() const
```

Границы Ctags · строки 307–307

```
307 Возвращает get() != nullptr
```

<a id="sym-1776953"></a>

## base::WeakPtr::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 318 · function

```
bool base::WeakPtr::MaybeValid() const
```

Возвращает результат ref_.MaybeValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–318

```
318 Возвращает ref_.MaybeValid()
```

<a id="sym-1776954"></a>

## base::WeakPtr::WasInvalidated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 325 · function

```
bool base::WeakPtr::WasInvalidated() const
```

AST · строки 325–325

```
325 Возвращает ptr_ && !ref_.IsValid()
```

<a id="sym-1776955"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 334 · function

```
base::WeakPtr::WeakPtr(const cef_internal::WeakReference & ref,T * ptr)
```

AST · строки 334–335

```
335 Инициализирует — : WeakPtrBase(ref, reinterpret_cast<uintptr_t>(ptr))
335 Пустое тело функции.
```

<a id="sym-1776956"></a>

## base::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 342 · function

```
bool base::operator !=(const WeakPtr<T> & weak_ptr,std::nullptr_t)
```

AST · строки 342–344

```
343 Возвращает !(weak_ptr == nullptr)
```

<a id="sym-1776957"></a>

## base::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 346 · function

```
bool base::operator !=(std::nullptr_t,const WeakPtr<T> & weak_ptr)
```

Результат определяет оператор != для левого операнда weak_ptr и правого операнда nullptr.

AST · строки 346–348

```
347 Возвращает weak_ptr != nullptr
```

<a id="sym-1776958"></a>

## base::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 350 · function

```
bool base::operator ==(const WeakPtr<T> & weak_ptr,std::nullptr_t)
```

AST · строки 350–352

```
351 Возвращает weak_ptr.get() == nullptr
```

<a id="sym-1776959"></a>

## base::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 354 · function

```
bool base::operator ==(std::nullptr_t,const WeakPtr<T> & weak_ptr)
```

Результат определяет оператор == для левого операнда weak_ptr и правого операнда nullptr.

AST · строки 354–356

```
355 Возвращает weak_ptr == nullptr
```

<a id="sym-1776960"></a>

## base::cef_internal::WeakPtrFactoryBase::WeakPtrFactoryBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 361 · prototype

```
base::cef_internal::WeakPtrFactoryBase::WeakPtrFactoryBase(uintptr_t ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1776961"></a>

## base::cef_internal::WeakPtrFactoryBase::~WeakPtrFactoryBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 362 · prototype

```
base::cef_internal::WeakPtrFactoryBase::~WeakPtrFactoryBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1776962"></a>

## base::WeakPtrFactory::WeakPtrFactory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 379 · prototype

```
base::WeakPtrFactory::WeakPtrFactory()
```

Явное объявление · строки 379–379

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776963"></a>

## base::WeakPtrFactory::WeakPtrFactory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 381 · function

```
base::WeakPtrFactory::WeakPtrFactory(T * ptr)
```

AST · строки 381–382

```
382 Инициализирует — : WeakPtrFactoryBase(reinterpret_cast<uintptr_t>(ptr))
382 Пустое тело функции.
```

<a id="sym-1776964"></a>

## base::WeakPtrFactory::WeakPtrFactory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 384 · prototype

```
base::WeakPtrFactory::WeakPtrFactory(const WeakPtrFactory &)
```

Явное объявление · строки 384–384

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776965"></a>

## base::WeakPtrFactory::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 385 · prototype

```
WeakPtrFactory & base::WeakPtrFactory::operator =(const WeakPtrFactory &)
```

Явное объявление · строки 385–385

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776966"></a>

## base::WeakPtrFactory::~WeakPtrFactory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 387 · prototype

```
base::WeakPtrFactory::~WeakPtrFactory()
```

Явное объявление · строки 387–387

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776967"></a>

## base::WeakPtrFactory::GetWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 389 · function

```
WeakPtr<T> base::WeakPtrFactory::GetWeakPtr() const
```

AST · строки 389–392

```
390 Возвращает WeakPtr<T>(weak_reference_owner_.GetRef(), reinterpret_cast<T*>(ptr_))
```

<a id="sym-1776968"></a>

## base::WeakPtrFactory::InvalidateWeakPtrs

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 397 · function

```
void base::WeakPtrFactory::InvalidateWeakPtrs()
```

AST · строки 397–400

```
398 Вызывает DCHECK(ptr_)
399 Вызывает weak_reference_owner_.Invalidate()
```

<a id="sym-1776969"></a>

## base::WeakPtrFactory::HasWeakPtrs

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 405 · function

```
bool base::WeakPtrFactory::HasWeakPtrs() const
```

AST · строки 405–408

```
406 Вызывает DCHECK(ptr_)
407 Возвращает weak_reference_owner_.HasRefs()
```

<a id="sym-1776970"></a>

## base::SupportsWeakPtr::SupportsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 421 · prototype

```
base::SupportsWeakPtr::SupportsWeakPtr()
```

Явное объявление · строки 421–421

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776971"></a>

## base::SupportsWeakPtr::SupportsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 423 · prototype

```
base::SupportsWeakPtr::SupportsWeakPtr(const SupportsWeakPtr &)
```

Явное объявление · строки 423–423

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1776972"></a>

## base::SupportsWeakPtr::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 424 · prototype

```
SupportsWeakPtr & base::SupportsWeakPtr::operator =(const SupportsWeakPtr &)
```

Явное объявление · строки 424–424

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1776973"></a>

## base::SupportsWeakPtr::AsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 426 · function

```
WeakPtr<T> base::SupportsWeakPtr::AsWeakPtr()
```

AST · строки 426–428

```
427 Возвращает WeakPtr<T>(weak_reference_owner_.GetRef(), static_cast<T*>(this))
```

<a id="sym-1776974"></a>

## base::SupportsWeakPtr::~SupportsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 431 · prototype

```
base::SupportsWeakPtr::~SupportsWeakPtr()
```

Явное объявление · строки 431–431

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1776975"></a>

## base::AsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/cef_weak_ptr.h, строка 461 · function

```
WeakPtr<Derived> base::AsWeakPtr(Derived * t)
```

AST · строки 461–463

```
462 Возвращает cef_internal::SupportsWeakPtrBase::StaticAsWeakPtr<Derived>(t)
```

<a id="sym-1776976"></a>

## base::cef_internal::UnretainedWrapper::UnretainedWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 107 · function

```
base::cef_internal::UnretainedWrapper::UnretainedWrapper(T * o)
```

AST · строки 107–107

```
107 Инициализирует — : ptr_(o)
107 Пустое тело функции.
```

<a id="sym-1776977"></a>

## base::cef_internal::UnretainedWrapper::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 108 · function

```
T * base::cef_internal::UnretainedWrapper::get() const
```

AST · строки 108–108

```
108 Возвращает ptr_
```

<a id="sym-1776978"></a>

## base::cef_internal::RetainedRefWrapper::RetainedRefWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 117 · function

```
base::cef_internal::RetainedRefWrapper::RetainedRefWrapper(T * o)
```

AST · строки 117–117

```
117 Инициализирует — : ptr_(o)
117 Пустое тело функции.
```

<a id="sym-1776979"></a>

## base::cef_internal::RetainedRefWrapper::RetainedRefWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 118 · function

```
base::cef_internal::RetainedRefWrapper::RetainedRefWrapper(scoped_refptr<T> o)
```

AST · строки 118–118

```
118 Инициализирует — : ptr_(std::move(o))
118 Пустое тело функции.
```

<a id="sym-1776980"></a>

## base::cef_internal::RetainedRefWrapper::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 119 · function

```
T * base::cef_internal::RetainedRefWrapper::get() const
```

Возвращает результат ptr_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает ptr_.get()
```

<a id="sym-1776981"></a>

## base::cef_internal::IgnoreResultHelper::IgnoreResultHelper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 127 · function

```
base::cef_internal::IgnoreResultHelper::IgnoreResultHelper(T functor)
```

AST · строки 127–127

```
127 Инициализирует — : functor_(std::move(functor))
127 Пустое тело функции.
```

<a id="sym-1776982"></a>

## base::cef_internal::IgnoreResultHelper::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 128 · function

```
base::cef_internal::IgnoreResultHelper::operator bool() const
```

Границы Ctags · строки 128–128

```
128 Возвращает !!functor_
```

<a id="sym-1776983"></a>

## base::cef_internal::OwnedWrapper::OwnedWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 136 · function

```
base::cef_internal::OwnedWrapper::OwnedWrapper(T * o)
```

AST · строки 136–136

```
136 Инициализирует — : ptr_(o)
136 Пустое тело функции.
```

<a id="sym-1776984"></a>

## base::cef_internal::OwnedWrapper::OwnedWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 137 · function

```
base::cef_internal::OwnedWrapper::OwnedWrapper(std::unique_ptr<T,Deleter> && ptr)
```

AST · строки 137–138

```
138 Инициализирует — : ptr_(std::move(ptr))
138 Пустое тело функции.
```

<a id="sym-1776985"></a>

## base::cef_internal::OwnedWrapper::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 139 · function

```
T * base::cef_internal::OwnedWrapper::get() const
```

Возвращает результат ptr_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает ptr_.get()
```

<a id="sym-1776986"></a>

## base::cef_internal::OwnedRefWrapper::OwnedRefWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 148 · function

```
base::cef_internal::OwnedRefWrapper::OwnedRefWrapper(const T & t)
```

AST · строки 148–148

```
148 Инициализирует — : t_(t)
148 Пустое тело функции.
```

<a id="sym-1776987"></a>

## base::cef_internal::OwnedRefWrapper::OwnedRefWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 149 · function

```
base::cef_internal::OwnedRefWrapper::OwnedRefWrapper(T && t)
```

AST · строки 149–149

```
149 Инициализирует — : t_(std::move(t))
149 Пустое тело функции.
```

<a id="sym-1776988"></a>

## base::cef_internal::OwnedRefWrapper::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 150 · function

```
T & base::cef_internal::OwnedRefWrapper::get() const
```

Границы Ctags · строки 150–150

```
150 Возвращает t_
```

<a id="sym-1776989"></a>

## base::cef_internal::PassedWrapper::PassedWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 182 · function

```
base::cef_internal::PassedWrapper::PassedWrapper(T && scoper)
```

AST · строки 182–183

```
183 Инициализирует — : is_valid_(true), scoper_(std::move(scoper))
183 Пустое тело функции.
```

<a id="sym-1776990"></a>

## base::cef_internal::PassedWrapper::PassedWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 184 · function

```
base::cef_internal::PassedWrapper::PassedWrapper(PassedWrapper && other)
```

AST · строки 184–185

```
185 Инициализирует — : is_valid_(other.is_valid_), scoper_(std::move(other.scoper_))
185 Пустое тело функции.
```

<a id="sym-1776991"></a>

## base::cef_internal::PassedWrapper::Take

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 186 · function

```
T base::cef_internal::PassedWrapper::Take() const
```

AST · строки 186–190

```
187 Вызывает CHECK(is_valid_)
188 Записывает в is_valid_ значение false
189 Возвращает std::move(scoper_)
```

<a id="sym-1776992"></a>

## base::cef_internal::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 201 · function

```
decltype(auto) base::cef_internal::Unwrap(T && o)
```

AST · строки 201–203

```
202 Возвращает Unwrapper<T>::Unwrap(std::forward<T>(o))
```

<a id="sym-1776993"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 412 · function

```
ExtractReturnType<RunType> base::cef_internal::FunctorTraits::Invoke(RunFunctor && functor,RunArgs &&...args)
```

AST · строки 412–415

```
414 Возвращает std::forward<RunFunctor>(functor)(std::forward<RunArgs>(args)...)
```

<a id="sym-1776994"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 427 · function

```
R base::cef_internal::FunctorTraits::Invoke(Function && function,RunArgs &&...args)
```

AST · строки 427–429

```
428 Возвращает std::forward<Function>(function)(std::forward<RunArgs>(args)...)
```

<a id="sym-1776995"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 443 · function

```
R base::cef_internal::FunctorTraits::Invoke(R (__stdcall * function)(Args...),RunArgs &&...args)
```

AST · строки 443–445

```
444 Возвращает function(std::forward<RunArgs>(args)...)
```

<a id="sym-1776996"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 457 · function

```
R base::cef_internal::FunctorTraits::Invoke(R (__fastcall * function)(Args...),RunArgs &&...args)
```

AST · строки 457–459

```
458 Возвращает function(std::forward<RunArgs>(args)...)
```

<a id="sym-1776997"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 487 · function

```
R base::cef_internal::FunctorTraits::Invoke(BlockType && block,RunArgs &&...args)
```

AST с фрагментами · строки 487–496

```
494 Объявляет — __attribute__((objc_precise_lifetime)) R (^scoped_block)(Args...) = block;
495 Возвращает scoped_block(std::forward<RunArgs>(args)...)
```

<a id="sym-1776998"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 509 · function

```
R base::cef_internal::FunctorTraits::Invoke(BlockType && block,RunArgs &&...args)
```

AST с фрагментами · строки 509–515

```
513 Объявляет — base::mac::ScopedBlock<R (^)(Args...)> scoped_block(block);
514 Возвращает scoped_block.get()(std::forward<RunArgs>(args)...)
```

<a id="sym-1776999"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 530 · function

```
R base::cef_internal::FunctorTraits::Invoke(Method method,ReceiverPtr && receiver_ptr,RunArgs &&...args)
```

AST · строки 530–534

```
533 Возвращает ((*receiver_ptr).*method)(std::forward<RunArgs>(args)...)
```

<a id="sym-1777000"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/base/internal/cef_bind_internal.h, строка 546 · function

```
R base::cef_internal::FunctorTraits::Invoke(Method method,ReceiverPtr && receiver_ptr,RunArgs &&...args)
```

AST · строки 546–550

```
549 Возвращает ((*receiver_ptr).*method)(std::forward<RunArgs>(args)...)
```

