# Записи 1778001–1779000

[По модулям](README.md) · [Предыдущий том](symbols-1778.md) · [Следующий том](symbols-1780.md)

<a id="sym-1778001"></a>

## CefPreferenceManager::HasPreference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_preference.h, строка 87 · prototype

```
bool CefPreferenceManager::HasPreference(const CefString & name)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778002"></a>

## CefPreferenceManager::GetPreference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_preference.h, строка 97 · prototype

```
CefRefPtr<CefValue> CefPreferenceManager::GetPreference(const CefString & name)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778003"></a>

## CefPreferenceManager::GetAllPreferences

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_preference.h, строка 108 · prototype

```
CefRefPtr<CefDictionaryValue> CefPreferenceManager::GetAllPreferences(bool include_defaults)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778004"></a>

## CefPreferenceManager::CanSetPreference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_preference.h, строка 118 · prototype

```
bool CefPreferenceManager::CanSetPreference(const CefString & name)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778005"></a>

## CefPreferenceManager::SetPreference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_preference.h, строка 129 · prototype

```
bool CefPreferenceManager::SetPreference(const CefString & name,CefRefPtr<CefValue> value,CefString & error)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778006"></a>

## CefPrintDialogCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_handler.h, строка 55 · prototype

```
void CefPrintDialogCallback::Continue(CefRefPtr<CefPrintSettings> settings)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778007"></a>

## CefPrintDialogCallback::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_handler.h, строка 61 · prototype

```
void CefPrintDialogCallback::Cancel()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778008"></a>

## CefPrintJobCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_handler.h, строка 74 · prototype

```
void CefPrintJobCallback::Continue()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778009"></a>

## CefPrintHandler::OnPrintStart

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_handler.h, строка 92 · prototype

```
void CefPrintHandler::OnPrintStart(CefRefPtr<CefBrowser> browser)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778010"></a>

## CefPrintHandler::OnPrintSettings

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_handler.h, строка 100 · prototype

```
void CefPrintHandler::OnPrintSettings(CefRefPtr<CefBrowser> browser,CefRefPtr<CefPrintSettings> settings,bool get_defaults)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778011"></a>

## CefPrintHandler::OnPrintDialog

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_handler.h, строка 110 · prototype

```
bool CefPrintHandler::OnPrintDialog(CefRefPtr<CefBrowser> browser,bool has_selection,CefRefPtr<CefPrintDialogCallback> callback)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778012"></a>

## CefPrintHandler::OnPrintJob

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_handler.h, строка 120 · prototype

```
bool CefPrintHandler::OnPrintJob(CefRefPtr<CefBrowser> browser,const CefString & document_name,const CefString & pdf_file_path,CefRefPtr<CefPrintJobCallback> callback)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778013"></a>

## CefPrintHandler::OnPrintReset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_handler.h, строка 129 · prototype

```
void CefPrintHandler::OnPrintReset(CefRefPtr<CefBrowser> browser)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778014"></a>

## CefPrintHandler::GetPdfPaperSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_handler.h, строка 136 · function

```
CefSize CefPrintHandler::GetPdfPaperSize(CefRefPtr<CefBrowser> browser,int device_units_per_inch)
```

Возвращает результат CefSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает CefSize()
```

<a id="sym-1778015"></a>

## CefPrintSettings::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 59 · prototype

```
CefRefPtr<CefPrintSettings> CefPrintSettings::Create()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778016"></a>

## CefPrintSettings::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 66 · prototype

```
bool CefPrintSettings::IsValid()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778017"></a>

## CefPrintSettings::IsReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 73 · prototype

```
bool CefPrintSettings::IsReadOnly()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778018"></a>

## CefPrintSettings::SetOrientation

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 79 · prototype

```
void CefPrintSettings::SetOrientation(bool landscape)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778019"></a>

## CefPrintSettings::IsLandscape

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 85 · prototype

```
bool CefPrintSettings::IsLandscape()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778020"></a>

## CefPrintSettings::SetPrinterPrintableArea

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 93 · prototype

```
void CefPrintSettings::SetPrinterPrintableArea(const CefSize & physical_size_device_units,const CefRect & printable_area_device_units,bool landscape_needs_flip)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778021"></a>

## CefPrintSettings::SetDeviceName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 102 · prototype

```
void CefPrintSettings::SetDeviceName(const CefString & name)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778022"></a>

## CefPrintSettings::GetDeviceName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 108 · prototype

```
CefString CefPrintSettings::GetDeviceName()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778023"></a>

## CefPrintSettings::SetDPI

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 114 · prototype

```
void CefPrintSettings::SetDPI(int dpi)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778024"></a>

## CefPrintSettings::GetDPI

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 120 · prototype

```
int CefPrintSettings::GetDPI()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778025"></a>

## CefPrintSettings::SetPageRanges

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 126 · prototype

```
void CefPrintSettings::SetPageRanges(const PageRangeList & ranges)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778026"></a>

## CefPrintSettings::GetPageRangesCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 132 · prototype

```
size_t CefPrintSettings::GetPageRangesCount()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778027"></a>

## CefPrintSettings::GetPageRanges

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 138 · prototype

```
void CefPrintSettings::GetPageRanges(PageRangeList & ranges)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778028"></a>

## CefPrintSettings::SetSelectionOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 144 · prototype

```
void CefPrintSettings::SetSelectionOnly(bool selection_only)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778029"></a>

## CefPrintSettings::IsSelectionOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 150 · prototype

```
bool CefPrintSettings::IsSelectionOnly()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778030"></a>

## CefPrintSettings::SetCollate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 156 · prototype

```
void CefPrintSettings::SetCollate(bool collate)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778031"></a>

## CefPrintSettings::WillCollate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 162 · prototype

```
bool CefPrintSettings::WillCollate()
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778032"></a>

## CefPrintSettings::SetColorModel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 168 · prototype

```
void CefPrintSettings::SetColorModel(ColorModel model)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778033"></a>

## CefPrintSettings::GetColorModel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 174 · prototype

```
ColorModel CefPrintSettings::GetColorModel()
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778034"></a>

## CefPrintSettings::SetCopies

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 180 · prototype

```
void CefPrintSettings::SetCopies(int copies)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778035"></a>

## CefPrintSettings::GetCopies

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 186 · prototype

```
int CefPrintSettings::GetCopies()
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778036"></a>

## CefPrintSettings::SetDuplexMode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 192 · prototype

```
void CefPrintSettings::SetDuplexMode(DuplexMode mode)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778037"></a>

## CefPrintSettings::GetDuplexMode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_print_settings.h, строка 198 · prototype

```
DuplexMode CefPrintSettings::GetDuplexMode()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778038"></a>

## CefProcessMessage::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_process_message.h, строка 57 · prototype

```
CefRefPtr<CefProcessMessage> CefProcessMessage::Create(const CefString & name)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778039"></a>

## CefProcessMessage::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_process_message.h, строка 64 · prototype

```
bool CefProcessMessage::IsValid()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778040"></a>

## CefProcessMessage::IsReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_process_message.h, строка 71 · prototype

```
bool CefProcessMessage::IsReadOnly()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778041"></a>

## CefProcessMessage::Copy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_process_message.h, строка 78 · prototype

```
CefRefPtr<CefProcessMessage> CefProcessMessage::Copy()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778042"></a>

## CefProcessMessage::GetName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_process_message.h, строка 84 · prototype

```
CefString CefProcessMessage::GetName()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778043"></a>

## CefProcessMessage::GetArgumentList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_process_message.h, строка 91 · prototype

```
CefRefPtr<CefListValue> CefProcessMessage::GetArgumentList()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778044"></a>

## CefProcessMessage::GetSharedMemoryRegion

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_process_message.h, строка 98 · prototype

```
CefRefPtr<CefSharedMemoryRegion> CefProcessMessage::GetSharedMemoryRegion()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778045"></a>

## CefLaunchProcess

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_process_util.h, строка 55 · prototype

```
bool CefLaunchProcess(CefRefPtr<CefCommandLine> command_line)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778046"></a>

## CefRenderHandler::GetAccessibilityHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 66 · function

```
CefRefPtr<CefAccessibilityHandler> CefRenderHandler::GetAccessibilityHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 66–68

```
67 Возвращает nullptr
```

<a id="sym-1778047"></a>

## CefRenderHandler::GetRootScreenRect

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 76 · function

```
bool CefRenderHandler::GetRootScreenRect(CefRefPtr<CefBrowser> browser,CefRect & rect)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–78

```
77 Возвращает false
```

<a id="sym-1778048"></a>

## CefRenderHandler::GetViewRect

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 85 · prototype

```
void CefRenderHandler::GetViewRect(CefRefPtr<CefBrowser> browser,CefRect & rect)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778049"></a>

## CefRenderHandler::GetScreenPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 94 · function

```
bool CefRenderHandler::GetScreenPoint(CefRefPtr<CefBrowser> browser,int viewX,int viewY,int & screenX,int & screenY)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–100

```
99 Возвращает false
```

<a id="sym-1778050"></a>

## CefRenderHandler::GetScreenInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 112 · function

```
bool CefRenderHandler::GetScreenInfo(CefRefPtr<CefBrowser> browser,CefScreenInfo & screen_info)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–115

```
114 Возвращает false
```

<a id="sym-1778051"></a>

## CefRenderHandler::OnPopupShow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 122 · function

```
void CefRenderHandler::OnPopupShow(CefRefPtr<CefBrowser> browser,bool show)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1778052"></a>

## CefRenderHandler::OnPopupSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 129 · function

```
void CefRenderHandler::OnPopupSize(CefRefPtr<CefBrowser> browser,const CefRect & rect)
```

AST · строки 129–130

```
129 Пустое тело функции.
```

<a id="sym-1778053"></a>

## CefRenderHandler::OnPaint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 144 · prototype

```
void CefRenderHandler::OnPaint(CefRefPtr<CefBrowser> browser,PaintElementType type,const RectList & dirtyRects,const void * buffer,int width,int height)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778054"></a>

## CefRenderHandler::OnAcceleratedPaint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 170 · function

```
void CefRenderHandler::OnAcceleratedPaint(CefRefPtr<CefBrowser> browser,PaintElementType type,const RectList & dirtyRects,const CefAcceleratedPaintInfo & info)
```

AST · строки 170–173

```
173 Пустое тело функции.
```

<a id="sym-1778055"></a>

## CefRenderHandler::GetTouchHandleSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 180 · function

```
void CefRenderHandler::GetTouchHandleSize(CefRefPtr<CefBrowser> browser,cef_horizontal_alignment_t orientation,CefSize & size)
```

AST · строки 180–182

```
182 Пустое тело функции.
```

<a id="sym-1778056"></a>

## CefRenderHandler::OnTouchHandleStateChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 189 · function

```
void CefRenderHandler::OnTouchHandleStateChanged(CefRefPtr<CefBrowser> browser,const CefTouchHandleState & state)
```

AST · строки 189–190

```
190 Пустое тело функции.
```

<a id="sym-1778057"></a>

## CefRenderHandler::StartDragging

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 208 · function

```
bool CefRenderHandler::StartDragging(CefRefPtr<CefBrowser> browser,CefRefPtr<CefDragData> drag_data,DragOperationsMask allowed_ops,int x,int y)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 208–214

```
213 Возвращает false
```

<a id="sym-1778058"></a>

## CefRenderHandler::UpdateDragCursor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 222 · function

```
void CefRenderHandler::UpdateDragCursor(CefRefPtr<CefBrowser> browser,DragOperation operation)
```

AST · строки 222–223

```
223 Пустое тело функции.
```

<a id="sym-1778059"></a>

## CefRenderHandler::OnScrollOffsetChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 229 · function

```
void CefRenderHandler::OnScrollOffsetChanged(CefRefPtr<CefBrowser> browser,double x,double y)
```

AST · строки 229–231

```
231 Пустое тело функции.
```

<a id="sym-1778060"></a>

## CefRenderHandler::OnImeCompositionRangeChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 239 · function

```
void CefRenderHandler::OnImeCompositionRangeChanged(CefRefPtr<CefBrowser> browser,const CefRange & selected_range,const RectList & character_bounds)
```

AST · строки 239–241

```
241 Пустое тело функции.
```

<a id="sym-1778061"></a>

## CefRenderHandler::OnTextSelectionChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 249 · function

```
void CefRenderHandler::OnTextSelectionChanged(CefRefPtr<CefBrowser> browser,const CefString & selected_text,const CefRange & selected_range)
```

AST · строки 249–251

```
251 Пустое тело функции.
```

<a id="sym-1778062"></a>

## CefRenderHandler::OnVirtualKeyboardRequested

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_handler.h, строка 260 · function

```
void CefRenderHandler::OnVirtualKeyboardRequested(CefRefPtr<CefBrowser> browser,TextInputMode input_mode)
```

AST · строки 260–261

```
261 Пустое тело функции.
```

<a id="sym-1778063"></a>

## CefRenderProcessHandler::OnWebKitInitialized

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_process_handler.h, строка 64 · function

```
void CefRenderProcessHandler::OnWebKitInitialized()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1778064"></a>

## CefRenderProcessHandler::OnBrowserCreated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_process_handler.h, строка 75 · function

```
void CefRenderProcessHandler::OnBrowserCreated(CefRefPtr<CefBrowser> browser,CefRefPtr<CefDictionaryValue> extra_info)
```

AST · строки 75–76

```
76 Пустое тело функции.
```

<a id="sym-1778065"></a>

## CefRenderProcessHandler::OnBrowserDestroyed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_process_handler.h, строка 82 · function

```
void CefRenderProcessHandler::OnBrowserDestroyed(CefRefPtr<CefBrowser> browser)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1778066"></a>

## CefRenderProcessHandler::GetLoadHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_process_handler.h, строка 88 · function

```
CefRefPtr<CefLoadHandler> CefRenderProcessHandler::GetLoadHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 88–88

```
88 Возвращает nullptr
```

<a id="sym-1778067"></a>

## CefRenderProcessHandler::OnContextCreated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_process_handler.h, строка 98 · function

```
void CefRenderProcessHandler::OnContextCreated(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefV8Context> context)
```

AST · строки 98–100

```
100 Пустое тело функции.
```

<a id="sym-1778068"></a>

## CefRenderProcessHandler::OnContextReleased

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_process_handler.h, строка 107 · function

```
void CefRenderProcessHandler::OnContextReleased(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefV8Context> context)
```

AST · строки 107–109

```
109 Пустое тело функции.
```

<a id="sym-1778069"></a>

## CefRenderProcessHandler::OnUncaughtException

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_process_handler.h, строка 117 · function

```
void CefRenderProcessHandler::OnUncaughtException(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefV8Context> context,CefRefPtr<CefV8Exception> exception,CefRefPtr<CefV8StackTrace> stackTrace)
```

AST · строки 117–121

```
121 Пустое тело функции.
```

<a id="sym-1778070"></a>

## CefRenderProcessHandler::OnFocusedNodeChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_process_handler.h, строка 132 · function

```
void CefRenderProcessHandler::OnFocusedNodeChanged(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefDOMNode> node)
```

AST · строки 132–134

```
134 Пустое тело функции.
```

<a id="sym-1778071"></a>

## CefRenderProcessHandler::OnProcessMessageReceived

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_render_process_handler.h, строка 142 · function

```
bool CefRenderProcessHandler::OnProcessMessageReceived(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefProcessId source_process,CefRefPtr<CefProcessMessage> message)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 142–147

```
146 Возвращает false
```

<a id="sym-1778072"></a>

## CefRequest::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 65 · prototype

```
CefRefPtr<CefRequest> CefRequest::Create()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778073"></a>

## CefRequest::IsReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 71 · prototype

```
bool CefRequest::IsReadOnly()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778074"></a>

## CefRequest::GetURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 77 · prototype

```
CefString CefRequest::GetURL()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778075"></a>

## CefRequest::SetURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 83 · prototype

```
void CefRequest::SetURL(const CefString & url)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778076"></a>

## CefRequest::GetMethod

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 90 · prototype

```
CefString CefRequest::GetMethod()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778077"></a>

## CefRequest::SetMethod

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 96 · prototype

```
void CefRequest::SetMethod(const CefString & method)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778078"></a>

## CefRequest::SetReferrer

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 104 · prototype

```
void CefRequest::SetReferrer(const CefString & referrer_url,ReferrerPolicy policy)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778079"></a>

## CefRequest::GetReferrerURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 111 · prototype

```
CefString CefRequest::GetReferrerURL()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778080"></a>

## CefRequest::GetReferrerPolicy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 117 · prototype

```
ReferrerPolicy CefRequest::GetReferrerPolicy()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778081"></a>

## CefRequest::GetPostData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 123 · prototype

```
CefRefPtr<CefPostData> CefRequest::GetPostData()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778082"></a>

## CefRequest::SetPostData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 129 · prototype

```
void CefRequest::SetPostData(CefRefPtr<CefPostData> postData)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778083"></a>

## CefRequest::GetHeaderMap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 135 · prototype

```
void CefRequest::GetHeaderMap(HeaderMap & headerMap)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778084"></a>

## CefRequest::SetHeaderMap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 142 · prototype

```
void CefRequest::SetHeaderMap(const HeaderMap & headerMap)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778085"></a>

## CefRequest::GetHeaderByName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 150 · prototype

```
CefString CefRequest::GetHeaderByName(const CefString & name)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778086"></a>

## CefRequest::SetHeaderByName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 159 · prototype

```
void CefRequest::SetHeaderByName(const CefString & name,const CefString & value,bool overwrite)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778087"></a>

## CefRequest::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 167 · prototype

```
void CefRequest::Set(const CefString & url,const CefString & method,CefRefPtr<CefPostData> postData,const HeaderMap & headerMap)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778088"></a>

## CefRequest::GetFlags

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 177 · prototype

```
int CefRequest::GetFlags()
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778089"></a>

## CefRequest::SetFlags

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 184 · prototype

```
void CefRequest::SetFlags(int flags)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778090"></a>

## CefRequest::GetFirstPartyForCookies

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 191 · prototype

```
CefString CefRequest::GetFirstPartyForCookies()
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778091"></a>

## CefRequest::SetFirstPartyForCookies

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 198 · prototype

```
void CefRequest::SetFirstPartyForCookies(const CefString & url)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778092"></a>

## CefRequest::GetResourceType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 205 · prototype

```
ResourceType CefRequest::GetResourceType()
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778093"></a>

## CefRequest::GetTransitionType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 213 · prototype

```
TransitionType CefRequest::GetTransitionType()
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778094"></a>

## CefRequest::GetIdentifier

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 221 · prototype

```
uint64_t CefRequest::GetIdentifier()
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778095"></a>

## CefPostData::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 237 · prototype

```
CefRefPtr<CefPostData> CefPostData::Create()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778096"></a>

## CefPostData::IsReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 243 · prototype

```
bool CefPostData::IsReadOnly()
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778097"></a>

## CefPostData::HasExcludedElements

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 252 · prototype

```
bool CefPostData::HasExcludedElements()
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778098"></a>

## CefPostData::GetElementCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 258 · prototype

```
size_t CefPostData::GetElementCount()
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778099"></a>

## CefPostData::GetElements

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 264 · prototype

```
void CefPostData::GetElements(ElementVector & elements)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778100"></a>

## CefPostData::RemoveElement

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 271 · prototype

```
bool CefPostData::RemoveElement(CefRefPtr<CefPostDataElement> element)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778101"></a>

## CefPostData::AddElement

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 277 · prototype

```
bool CefPostData::AddElement(CefRefPtr<CefPostDataElement> element)
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778102"></a>

## CefPostData::RemoveElements

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 283 · prototype

```
void CefPostData::RemoveElements()
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778103"></a>

## CefPostDataElement::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 302 · prototype

```
CefRefPtr<CefPostDataElement> CefPostDataElement::Create()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778104"></a>

## CefPostDataElement::IsReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 308 · prototype

```
bool CefPostDataElement::IsReadOnly()
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778105"></a>

## CefPostDataElement::SetToEmpty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 314 · prototype

```
void CefPostDataElement::SetToEmpty()
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778106"></a>

## CefPostDataElement::SetToFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 320 · prototype

```
void CefPostDataElement::SetToFile(const CefString & fileName)
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778107"></a>

## CefPostDataElement::SetToBytes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 327 · prototype

```
void CefPostDataElement::SetToBytes(size_t size,const void * bytes)
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778108"></a>

## CefPostDataElement::GetType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 333 · prototype

```
Type CefPostDataElement::GetType()
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778109"></a>

## CefPostDataElement::GetFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 339 · prototype

```
CefString CefPostDataElement::GetFile()
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778110"></a>

## CefPostDataElement::GetBytesCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 345 · prototype

```
size_t CefPostDataElement::GetBytesCount()
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778111"></a>

## CefPostDataElement::GetBytes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request.h, строка 352 · prototype

```
size_t CefPostDataElement::GetBytes(size_t size,void * bytes)
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778112"></a>

## CefResolveCallback::OnResolveCompleted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 64 · prototype

```
void CefResolveCallback::OnResolveCompleted(cef_errorcode_t result,const std::vector<CefString> & resolved_ips)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778113"></a>

## CefRequestContext::GetGlobalContext

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 92 · prototype

```
CefRefPtr<CefRequestContext> CefRequestContext::GetGlobalContext()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778114"></a>

## CefRequestContext::CreateContext

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 99 · prototype

```
CefRefPtr<CefRequestContext> CefRequestContext::CreateContext(const CefRequestContextSettings & settings,CefRefPtr<CefRequestContextHandler> handler)
```

Комментарий исходника

```
--cef(optional_param=handler)--
```

<a id="sym-1778115"></a>

## CefRequestContext::CreateContext

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 108 · prototype

```
CefRefPtr<CefRequestContext> CefRequestContext::CreateContext(CefRefPtr<CefRequestContext> other,CefRefPtr<CefRequestContextHandler> handler)
```

Комментарий исходника

```
--cef(capi_name=cef_create_context_shared,optional_param=handler)--
```

<a id="sym-1778116"></a>

## CefRequestContext::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 117 · prototype

```
bool CefRequestContext::IsSame(CefRefPtr<CefRequestContext> other)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778117"></a>

## CefRequestContext::IsSharingWith

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 123 · prototype

```
bool CefRequestContext::IsSharingWith(CefRefPtr<CefRequestContext> other)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778118"></a>

## CefRequestContext::IsGlobal

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 131 · prototype

```
bool CefRequestContext::IsGlobal()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778119"></a>

## CefRequestContext::GetHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 137 · prototype

```
CefRefPtr<CefRequestContextHandler> CefRequestContext::GetHandler()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778120"></a>

## CefRequestContext::GetCachePath

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 144 · prototype

```
CefString CefRequestContext::GetCachePath()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778121"></a>

## CefRequestContext::GetCookieManager

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 152 · prototype

```
CefRefPtr<CefCookieManager> CefRequestContext::GetCookieManager(CefRefPtr<CefCompletionCallback> callback)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778122"></a>

## CefRequestContext::RegisterSchemeHandlerFactory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 169 · prototype

```
bool CefRequestContext::RegisterSchemeHandlerFactory(const CefString & scheme_name,const CefString & domain_name,CefRefPtr<CefSchemeHandlerFactory> factory)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778123"></a>

## CefRequestContext::ClearSchemeHandlerFactories

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 179 · prototype

```
bool CefRequestContext::ClearSchemeHandlerFactories()
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778124"></a>

## CefRequestContext::ClearCertificateExceptions

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 190 · prototype

```
void CefRequestContext::ClearCertificateExceptions(CefRefPtr<CefCompletionCallback> callback)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778125"></a>

## CefRequestContext::ClearHttpAuthCredentials

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 199 · prototype

```
void CefRequestContext::ClearHttpAuthCredentials(CefRefPtr<CefCompletionCallback> callback)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778126"></a>

## CefRequestContext::CloseAllConnections

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 209 · prototype

```
void CefRequestContext::CloseAllConnections(CefRefPtr<CefCompletionCallback> callback)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778127"></a>

## CefRequestContext::ResolveHost

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 217 · prototype

```
void CefRequestContext::ResolveHost(const CefString & origin,CefRefPtr<CefResolveCallback> callback)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778128"></a>

## CefRequestContext::GetMediaRouter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 226 · prototype

```
CefRefPtr<CefMediaRouter> CefRequestContext::GetMediaRouter(CefRefPtr<CefCompletionCallback> callback)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778129"></a>

## CefRequestContext::GetWebsiteSetting

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 236 · prototype

```
CefRefPtr<CefValue> CefRequestContext::GetWebsiteSetting(const CefString & requesting_url,const CefString & top_level_url,cef_content_setting_types_t content_type)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778130"></a>

## CefRequestContext::SetWebsiteSetting

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 257 · prototype

```
void CefRequestContext::SetWebsiteSetting(const CefString & requesting_url,const CefString & top_level_url,cef_content_setting_types_t content_type,CefRefPtr<CefValue> value)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778131"></a>

## CefRequestContext::GetContentSetting

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 270 · prototype

```
cef_content_setting_values_t CefRequestContext::GetContentSetting(const CefString & requesting_url,const CefString & top_level_url,cef_content_setting_types_t content_type)
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778132"></a>

## CefRequestContext::SetContentSetting

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 290 · prototype

```
void CefRequestContext::SetContentSetting(const CefString & requesting_url,const CefString & top_level_url,cef_content_setting_types_t content_type,cef_content_setting_values_t value)
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778133"></a>

## CefRequestContext::SetChromeColorScheme

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 303 · prototype

```
void CefRequestContext::SetChromeColorScheme(cef_color_variant_t variant,cef_color_t user_color)
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778134"></a>

## CefRequestContext::GetChromeColorSchemeMode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 311 · prototype

```
cef_color_variant_t CefRequestContext::GetChromeColorSchemeMode()
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778135"></a>

## CefRequestContext::GetChromeColorSchemeColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 318 · prototype

```
cef_color_t CefRequestContext::GetChromeColorSchemeColor()
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778136"></a>

## CefRequestContext::GetChromeColorSchemeVariant

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context.h, строка 325 · prototype

```
cef_color_variant_t CefRequestContext::GetChromeColorSchemeVariant()
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778137"></a>

## CefRequestContextHandler::OnRequestContextInitialized

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context_handler.h, строка 61 · function

```
void CefRequestContextHandler::OnRequestContextInitialized(CefRefPtr<CefRequestContext> request_context)
```

AST · строки 61–62

```
62 Пустое тело функции.
```

<a id="sym-1778138"></a>

## CefRequestContextHandler::GetResourceRequestHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_context_handler.h, строка 84 · function

```
CefRefPtr<CefResourceRequestHandler> CefRequestContextHandler::GetResourceRequestHandler(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,bool is_navigation,bool is_download,const CefString & request_initiator,bool & disable_default_handling)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 84–93

```
92 Возвращает nullptr
```

<a id="sym-1778139"></a>

## CefSelectClientCertificateCallback::Select

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_handler.h, строка 65 · prototype

```
void CefSelectClientCertificateCallback::Select(CefRefPtr<CefX509Certificate> cert)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778140"></a>

## CefRequestHandler::OnBeforeBrowse

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_handler.h, строка 92 · function

```
bool CefRequestHandler::OnBeforeBrowse(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,bool user_gesture,bool is_redirect)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–98

```
97 Возвращает false
```

<a id="sym-1778141"></a>

## CefRequestHandler::OnOpenURLFromTab

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_handler.h, строка 117 · function

```
bool CefRequestHandler::OnOpenURLFromTab(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,const CefString & target_url,WindowOpenDisposition target_disposition,bool user_gesture)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 117–123

```
122 Возвращает false
```

<a id="sym-1778142"></a>

## CefRequestHandler::GetResourceRequestHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_handler.h, строка 141 · function

```
CefRefPtr<CefResourceRequestHandler> CefRequestHandler::GetResourceRequestHandler(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,bool is_navigation,bool is_download,const CefString & request_initiator,bool & disable_default_handling)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 141–150

```
149 Возвращает nullptr
```

<a id="sym-1778143"></a>

## CefRequestHandler::GetAuthCredentials

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_handler.h, строка 165 · function

```
bool CefRequestHandler::GetAuthCredentials(CefRefPtr<CefBrowser> browser,const CefString & origin_url,bool isProxy,const CefString & host,int port,const CefString & realm,const CefString & scheme,CefRefPtr<CefAuthCallback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 165–174

```
173 Возвращает false
```

<a id="sym-1778144"></a>

## CefRequestHandler::OnCertificateError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_handler.h, строка 185 · function

```
bool CefRequestHandler::OnCertificateError(CefRefPtr<CefBrowser> browser,cef_errorcode_t cert_error,const CefString & request_url,CefRefPtr<CefSSLInfo> ssl_info,CefRefPtr<CefCallback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 185–191

```
190 Возвращает false
```

<a id="sym-1778145"></a>

## CefRequestHandler::OnSelectClientCertificate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_handler.h, строка 207 · function

```
bool CefRequestHandler::OnSelectClientCertificate(CefRefPtr<CefBrowser> browser,bool isProxy,const CefString & host,int port,const X509CertificateList & certificates,CefRefPtr<CefSelectClientCertificateCallback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 207–215

```
214 Возвращает false
```

<a id="sym-1778146"></a>

## CefRequestHandler::OnRenderViewReady

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_handler.h, строка 223 · function

```
void CefRequestHandler::OnRenderViewReady(CefRefPtr<CefBrowser> browser)
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1778147"></a>

## CefRequestHandler::OnRenderProcessUnresponsive

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_handler.h, строка 244 · function

```
bool CefRequestHandler::OnRenderProcessUnresponsive(CefRefPtr<CefBrowser> browser,CefRefPtr<CefUnresponsiveProcessCallback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 244–248

```
247 Возвращает false
```

<a id="sym-1778148"></a>

## CefRequestHandler::OnRenderProcessResponsive

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_handler.h, строка 256 · function

```
void CefRequestHandler::OnRenderProcessResponsive(CefRefPtr<CefBrowser> browser)
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-1778149"></a>

## CefRequestHandler::OnRenderProcessTerminated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_handler.h, строка 267 · function

```
void CefRequestHandler::OnRenderProcessTerminated(CefRefPtr<CefBrowser> browser,TerminationStatus status,int error_code,const CefString & error_string)
```

AST · строки 267–270

```
270 Пустое тело функции.
```

<a id="sym-1778150"></a>

## CefRequestHandler::OnDocumentAvailableInMainFrame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_request_handler.h, строка 277 · function

```
void CefRequestHandler::OnDocumentAvailableInMainFrame(CefRefPtr<CefBrowser> browser)
```

AST · строки 277–277

```
277 Пустое тело функции.
```

<a id="sym-1778151"></a>

## CefResourceBundle::GetGlobal

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_bundle.h, строка 60 · prototype

```
CefRefPtr<CefResourceBundle> CefResourceBundle::GetGlobal()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778152"></a>

## CefResourceBundle::GetLocalizedString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_bundle.h, строка 68 · prototype

```
CefString CefResourceBundle::GetLocalizedString(int string_id)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778153"></a>

## CefResourceBundle::GetDataResource

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_bundle.h, строка 76 · prototype

```
CefRefPtr<CefBinaryValue> CefResourceBundle::GetDataResource(int resource_id)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778154"></a>

## CefResourceBundle::GetDataResourceForScale

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_bundle.h, строка 86 · prototype

```
CefRefPtr<CefBinaryValue> CefResourceBundle::GetDataResourceForScale(int resource_id,ScaleFactor scale_factor)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778155"></a>

## CefResourceBundleHandler::GetLocalizedString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_bundle_handler.h, строка 60 · prototype

```
bool CefResourceBundleHandler::GetLocalizedString(int string_id,CefString & string)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778156"></a>

## CefResourceBundleHandler::GetDataResource

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_bundle_handler.h, строка 71 · prototype

```
bool CefResourceBundleHandler::GetDataResource(int resource_id,void * & data,size_t & data_size)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778157"></a>

## CefResourceBundleHandler::GetDataResourceForScale

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_bundle_handler.h, строка 84 · prototype

```
bool CefResourceBundleHandler::GetDataResourceForScale(int resource_id,ScaleFactor scale_factor,void * & data,size_t & data_size)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778158"></a>

## CefResourceSkipCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_handler.h, строка 61 · prototype

```
void CefResourceSkipCallback::Continue(int64_t bytes_skipped)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778159"></a>

## CefResourceReadCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_handler.h, строка 79 · prototype

```
void CefResourceReadCallback::Continue(int bytes_read)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778160"></a>

## CefResourceHandler::Open

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_handler.h, строка 100 · function

```
bool CefResourceHandler::Open(CefRefPtr<CefRequest> request,bool & handle_request,CefRefPtr<CefCallback> callback)
```

AST · строки 100–105

```
103 Записывает в handle_request значение false
104 Возвращает false
```

<a id="sym-1778161"></a>

## CefResourceHandler::ProcessRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_handler.h, строка 117 · function

```
bool CefResourceHandler::ProcessRequest(CefRefPtr<CefRequest> request,CefRefPtr<CefCallback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 117–120

```
119 Возвращает false
```

<a id="sym-1778162"></a>

## CefResourceHandler::GetResponseHeaders

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_handler.h, строка 138 · prototype

```
void CefResourceHandler::GetResponseHeaders(CefRefPtr<CefResponse> response,int64_t & response_length,CefString & redirectUrl)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778163"></a>

## CefResourceHandler::Skip

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_handler.h, строка 152 · function

```
bool CefResourceHandler::Skip(int64_t bytes_to_skip,int64_t & bytes_skipped,CefRefPtr<CefResourceSkipCallback> callback)
```

AST · строки 152–157

```
155 Записывает в bytes_skipped значение -2
156 Возвращает false
```

<a id="sym-1778164"></a>

## CefResourceHandler::Read

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_handler.h, строка 173 · function

```
bool CefResourceHandler::Read(void * data_out,int bytes_to_read,int & bytes_read,CefRefPtr<CefResourceReadCallback> callback)
```

AST · строки 173–179

```
177 Записывает в bytes_read значение -1
178 Возвращает false
```

<a id="sym-1778165"></a>

## CefResourceHandler::ReadResponse

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_handler.h, строка 191 · function

```
bool CefResourceHandler::ReadResponse(void * data_out,int bytes_to_read,int & bytes_read,CefRefPtr<CefCallback> callback)
```

AST · строки 191–197

```
195 Записывает в bytes_read значение -2
196 Возвращает false
```

<a id="sym-1778166"></a>

## CefResourceHandler::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_handler.h, строка 203 · prototype

```
void CefResourceHandler::Cancel()
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778167"></a>

## CefResourceRequestHandler::GetCookieAccessFilter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_request_handler.h, строка 71 · function

```
CefRefPtr<CefCookieAccessFilter> CefResourceRequestHandler::GetCookieAccessFilter(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 71–76

```
75 Возвращает nullptr
```

<a id="sym-1778168"></a>

## CefResourceRequestHandler::OnBeforeResourceLoad

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_request_handler.h, строка 91 · function

```
ReturnValue CefResourceRequestHandler::OnBeforeResourceLoad(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,CefRefPtr<CefCallback> callback)
```

AST · строки 91–96

```
95 Возвращает RV_CONTINUE
```

<a id="sym-1778169"></a>

## CefResourceRequestHandler::GetResourceHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_request_handler.h, строка 107 · function

```
CefRefPtr<CefResourceHandler> CefResourceRequestHandler::GetResourceHandler(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 107–112

```
111 Возвращает nullptr
```

<a id="sym-1778170"></a>

## CefResourceRequestHandler::OnResourceRedirect

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_request_handler.h, строка 125 · function

```
void CefResourceRequestHandler::OnResourceRedirect(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,CefRefPtr<CefResponse> response,CefString & new_url)
```

AST · строки 125–129

```
129 Пустое тело функции.
```

<a id="sym-1778171"></a>

## CefResourceRequestHandler::OnResourceResponse

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_request_handler.h, строка 145 · function

```
bool CefResourceRequestHandler::OnResourceResponse(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,CefRefPtr<CefResponse> response)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 145–150

```
149 Возвращает false
```

<a id="sym-1778172"></a>

## CefResourceRequestHandler::GetResourceResponseFilter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_request_handler.h, строка 160 · function

```
CefRefPtr<CefResponseFilter> CefResourceRequestHandler::GetResourceResponseFilter(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,CefRefPtr<CefResponse> response)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 160–166

```
165 Возвращает nullptr
```

<a id="sym-1778173"></a>

## CefResourceRequestHandler::OnResourceLoadComplete

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_request_handler.h, строка 185 · function

```
void CefResourceRequestHandler::OnResourceLoadComplete(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,CefRefPtr<CefResponse> response,URLRequestStatus status,int64_t received_content_length)
```

AST · строки 185–190

```
190 Пустое тело функции.
```

<a id="sym-1778174"></a>

## CefResourceRequestHandler::OnProtocolExecution

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_request_handler.h, строка 203 · function

```
void CefResourceRequestHandler::OnProtocolExecution(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,bool & allow_os_execution)
```

AST · строки 203–206

```
206 Пустое тело функции.
```

<a id="sym-1778175"></a>

## CefCookieAccessFilter::CanSendCookie

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_request_handler.h, строка 225 · function

```
bool CefCookieAccessFilter::CanSendCookie(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,const CefCookie & cookie)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 225–230

```
229 Возвращает true
```

<a id="sym-1778176"></a>

## CefCookieAccessFilter::CanSaveCookie

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_resource_request_handler.h, строка 241 · function

```
bool CefCookieAccessFilter::CanSaveCookie(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,CefRefPtr<CefResponse> response,const CefCookie & cookie)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 241–247

```
246 Возвращает true
```

<a id="sym-1778177"></a>

## CefResponse::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 58 · prototype

```
CefRefPtr<CefResponse> CefResponse::Create()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778178"></a>

## CefResponse::IsReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 64 · prototype

```
bool CefResponse::IsReadOnly()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778179"></a>

## CefResponse::GetError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 70 · prototype

```
cef_errorcode_t CefResponse::GetError()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778180"></a>

## CefResponse::SetError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 77 · prototype

```
void CefResponse::SetError(cef_errorcode_t error)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778181"></a>

## CefResponse::GetStatus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 83 · prototype

```
int CefResponse::GetStatus()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778182"></a>

## CefResponse::SetStatus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 89 · prototype

```
void CefResponse::SetStatus(int status)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778183"></a>

## CefResponse::GetStatusText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 95 · prototype

```
CefString CefResponse::GetStatusText()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778184"></a>

## CefResponse::SetStatusText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 101 · prototype

```
void CefResponse::SetStatusText(const CefString & statusText)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778185"></a>

## CefResponse::GetMimeType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 107 · prototype

```
CefString CefResponse::GetMimeType()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778186"></a>

## CefResponse::SetMimeType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 113 · prototype

```
void CefResponse::SetMimeType(const CefString & mimeType)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778187"></a>

## CefResponse::GetCharset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 119 · prototype

```
CefString CefResponse::GetCharset()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778188"></a>

## CefResponse::SetCharset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 125 · prototype

```
void CefResponse::SetCharset(const CefString & charset)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778189"></a>

## CefResponse::GetHeaderByName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 131 · prototype

```
CefString CefResponse::GetHeaderByName(const CefString & name)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778190"></a>

## CefResponse::SetHeaderByName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 139 · prototype

```
void CefResponse::SetHeaderByName(const CefString & name,const CefString & value,bool overwrite)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778191"></a>

## CefResponse::GetHeaderMap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 147 · prototype

```
void CefResponse::GetHeaderMap(HeaderMap & headerMap)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778192"></a>

## CefResponse::SetHeaderMap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 153 · prototype

```
void CefResponse::SetHeaderMap(const HeaderMap & headerMap)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778193"></a>

## CefResponse::GetURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 159 · prototype

```
CefString CefResponse::GetURL()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778194"></a>

## CefResponse::SetURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response.h, строка 165 · prototype

```
void CefResponse::SetURL(const CefString & url)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778195"></a>

## CefResponseFilter::InitFilter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response_filter.h, строка 57 · prototype

```
bool CefResponseFilter::InitFilter()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778196"></a>

## CefResponseFilter::Filter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_response_filter.h, строка 91 · prototype

```
FilterStatus CefResponseFilter::Filter(void * data_in,size_t data_in_size,size_t & data_in_read,void * data_out,size_t data_out_size,size_t & data_out_written)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778197"></a>

## cef_sandbox_info_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_sandbox_win.h, строка 64 · prototype

```
void * cef_sandbox_info_create(void)
```

Комментарий исходника

```

Create the sandbox information object for this process. It is safe to create
multiple of this object and to destroy the object immediately after passing
into the CefExecuteProcess() and/or CefInitialize() functions.
```

<a id="sym-1778198"></a>

## cef_sandbox_info_destroy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_sandbox_win.h, строка 69 · prototype

```
void cef_sandbox_info_destroy(void * sandbox_info)
```

Комментарий исходника

```

Destroy the specified sandbox information object.
```

<a id="sym-1778199"></a>

## CefScopedSandboxInfo::CefScopedSandboxInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_sandbox_win.h, строка 79 · function

```
CefScopedSandboxInfo::CefScopedSandboxInfo()
```

AST · строки 79–79

```
79 Записывает в sandbox_info_ значение cef_sandbox_info_create()
```

<a id="sym-1778200"></a>

## CefScopedSandboxInfo::~CefScopedSandboxInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_sandbox_win.h, строка 80 · function

```
CefScopedSandboxInfo::~CefScopedSandboxInfo()
```

Передаёт управление cef_sandbox_info_destroy с аргументами sandbox_info_. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает cef_sandbox_info_destroy(sandbox_info_)
```

<a id="sym-1778201"></a>

## CefScopedSandboxInfo::sandbox_info

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_sandbox_win.h, строка 82 · function

```
void * CefScopedSandboxInfo::sandbox_info() const
```

AST · строки 82–82

```
82 Возвращает sandbox_info_
```

<a id="sym-1778202"></a>

## CefRegisterSchemeHandlerFactory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_scheme.h, строка 65 · prototype

```
bool CefRegisterSchemeHandlerFactory(const CefString & scheme_name,const CefString & domain_name,CefRefPtr<CefSchemeHandlerFactory> factory)
```

Комментарий исходника

```
--cef(optional_param=domain_name,optional_param=factory)--
```

<a id="sym-1778203"></a>

## CefClearSchemeHandlerFactories

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_scheme.h, строка 77 · prototype

```
bool CefClearSchemeHandlerFactories()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778204"></a>

## CefSchemeRegistrar::AddCustomScheme

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_scheme.h, строка 96 · prototype

```
bool CefSchemeRegistrar::AddCustomScheme(const CefString & scheme_name,int options)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778205"></a>

## CefSchemeHandlerFactory::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_scheme.h, строка 115 · prototype

```
CefRefPtr<CefResourceHandler> CefSchemeHandlerFactory::Create(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,const CefString & scheme_name,CefRefPtr<CefRequest> request)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778206"></a>

## CefServer::CreateServer

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 77 · prototype

```
void CefServer::CreateServer(const CefString & address,uint16_t port,int backlog,CefRefPtr<CefServerHandler> handler)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778207"></a>

## CefServer::GetTaskRunner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 86 · prototype

```
CefRefPtr<CefTaskRunner> CefServer::GetTaskRunner()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778208"></a>

## CefServer::Shutdown

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 94 · prototype

```
void CefServer::Shutdown()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778209"></a>

## CefServer::IsRunning

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 103 · prototype

```
bool CefServer::IsRunning()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778210"></a>

## CefServer::GetAddress

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 109 · prototype

```
CefString CefServer::GetAddress()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778211"></a>

## CefServer::HasConnection

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 116 · prototype

```
bool CefServer::HasConnection()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778212"></a>

## CefServer::IsValidConnection

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 123 · prototype

```
bool CefServer::IsValidConnection(int connection_id)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778213"></a>

## CefServer::SendHttp200Response

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 133 · prototype

```
void CefServer::SendHttp200Response(int connection_id,const CefString & content_type,const void * data,size_t data_size)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778214"></a>

## CefServer::SendHttp404Response

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 144 · prototype

```
void CefServer::SendHttp404Response(int connection_id)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778215"></a>

## CefServer::SendHttp500Response

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 153 · prototype

```
void CefServer::SendHttp500Response(int connection_id,const CefString & error_message)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778216"></a>

## CefServer::SendHttpResponse

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 171 · prototype

```
void CefServer::SendHttpResponse(int connection_id,int response_code,const CefString & content_type,int64_t content_length,const HeaderMap & extra_headers)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778217"></a>

## CefServer::SendRawData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 186 · prototype

```
void CefServer::SendRawData(int connection_id,const void * data,size_t data_size)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778218"></a>

## CefServer::CloseConnection

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 195 · prototype

```
void CefServer::CloseConnection(int connection_id)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778219"></a>

## CefServer::SendWebSocketMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 204 · prototype

```
void CefServer::SendWebSocketMessage(int connection_id,const void * data,size_t data_size)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778220"></a>

## CefServerHandler::OnServerCreated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 228 · prototype

```
void CefServerHandler::OnServerCreated(CefRefPtr<CefServer> server)
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778221"></a>

## CefServerHandler::OnServerDestroyed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 237 · prototype

```
void CefServerHandler::OnServerDestroyed(CefRefPtr<CefServer> server)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778222"></a>

## CefServerHandler::OnClientConnected

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 245 · prototype

```
void CefServerHandler::OnClientConnected(CefRefPtr<CefServer> server,int connection_id)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778223"></a>

## CefServerHandler::OnClientDisconnected

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 257 · prototype

```
void CefServerHandler::OnClientDisconnected(CefRefPtr<CefServer> server,int connection_id)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778224"></a>

## CefServerHandler::OnHttpRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 268 · prototype

```
void CefServerHandler::OnHttpRequest(CefRefPtr<CefServer> server,int connection_id,const CefString & client_address,CefRefPtr<CefRequest> request)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778225"></a>

## CefServerHandler::OnWebSocketRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 288 · prototype

```
void CefServerHandler::OnWebSocketRequest(CefRefPtr<CefServer> server,int connection_id,const CefString & client_address,CefRefPtr<CefRequest> request,CefRefPtr<CefCallback> callback)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778226"></a>

## CefServerHandler::OnWebSocketConnected

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 300 · prototype

```
void CefServerHandler::OnWebSocketConnected(CefRefPtr<CefServer> server,int connection_id)
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778227"></a>

## CefServerHandler::OnWebSocketMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_server.h, строка 311 · prototype

```
void CefServerHandler::OnWebSocketMessage(CefRefPtr<CefServer> server,int connection_id,const void * data,size_t data_size)
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778228"></a>

## CefSharedMemoryRegion::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_shared_memory_region.h, строка 53 · prototype

```
bool CefSharedMemoryRegion::IsValid()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778229"></a>

## CefSharedMemoryRegion::Size

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_shared_memory_region.h, строка 59 · prototype

```
size_t CefSharedMemoryRegion::Size()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778230"></a>

## CefSharedMemoryRegion::Memory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_shared_memory_region.h, строка 66 · prototype

```
void * CefSharedMemoryRegion::Memory()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778231"></a>

## CefSharedProcessMessageBuilder::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_shared_process_message_builder.h, строка 56 · prototype

```
CefRefPtr<CefSharedProcessMessageBuilder> CefSharedProcessMessageBuilder::Create(const CefString & name,size_t byte_size)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778232"></a>

## CefSharedProcessMessageBuilder::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_shared_process_message_builder.h, строка 62 · prototype

```
bool CefSharedProcessMessageBuilder::IsValid()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778233"></a>

## CefSharedProcessMessageBuilder::Size

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_shared_process_message_builder.h, строка 69 · prototype

```
size_t CefSharedProcessMessageBuilder::Size()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778234"></a>

## CefSharedProcessMessageBuilder::Memory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_shared_process_message_builder.h, строка 77 · prototype

```
void * CefSharedProcessMessageBuilder::Memory()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778235"></a>

## CefSharedProcessMessageBuilder::Build

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_shared_process_message_builder.h, строка 84 · prototype

```
CefRefPtr<CefProcessMessage> CefSharedProcessMessageBuilder::Build()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778236"></a>

## CefSSLInfo::GetCertStatus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_ssl_info.h, строка 56 · prototype

```
cef_cert_status_t CefSSLInfo::GetCertStatus()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778237"></a>

## CefSSLInfo::GetX509Certificate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_ssl_info.h, строка 62 · prototype

```
CefRefPtr<CefX509Certificate> CefSSLInfo::GetX509Certificate()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778238"></a>

## CefIsCertStatusError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_ssl_info.h, строка 69 · prototype

```
bool CefIsCertStatusError(cef_cert_status_t status)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778239"></a>

## CefSSLStatus::IsSecureConnection

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_ssl_status.h, строка 55 · prototype

```
bool CefSSLStatus::IsSecureConnection()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778240"></a>

## CefSSLStatus::GetCertStatus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_ssl_status.h, строка 62 · prototype

```
cef_cert_status_t CefSSLStatus::GetCertStatus()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778241"></a>

## CefSSLStatus::GetSSLVersion

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_ssl_status.h, строка 68 · prototype

```
cef_ssl_version_t CefSSLStatus::GetSSLVersion()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778242"></a>

## CefSSLStatus::GetContentStatus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_ssl_status.h, строка 74 · prototype

```
cef_ssl_content_status_t CefSSLStatus::GetContentStatus()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778243"></a>

## CefSSLStatus::GetX509Certificate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_ssl_status.h, строка 80 · prototype

```
CefRefPtr<CefX509Certificate> CefSSLStatus::GetX509Certificate()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778244"></a>

## CefReadHandler::Read

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 53 · prototype

```
size_t CefReadHandler::Read(void * ptr,size_t size,size_t n)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778245"></a>

## CefReadHandler::Seek

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 61 · prototype

```
int CefReadHandler::Seek(int64_t offset,int whence)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778246"></a>

## CefReadHandler::Tell

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 67 · prototype

```
int64_t CefReadHandler::Tell()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778247"></a>

## CefReadHandler::Eof

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 73 · prototype

```
int CefReadHandler::Eof()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778248"></a>

## CefReadHandler::MayBlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 81 · prototype

```
bool CefReadHandler::MayBlock()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778249"></a>

## CefStreamReader::CreateForFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 95 · prototype

```
CefRefPtr<CefStreamReader> CefStreamReader::CreateForFile(const CefString & fileName)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778250"></a>

## CefStreamReader::CreateForData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 101 · prototype

```
CefRefPtr<CefStreamReader> CefStreamReader::CreateForData(void * data,size_t size)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778251"></a>

## CefStreamReader::CreateForHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 107 · prototype

```
CefRefPtr<CefStreamReader> CefStreamReader::CreateForHandler(CefRefPtr<CefReadHandler> handler)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778252"></a>

## CefStreamReader::Read

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 114 · prototype

```
size_t CefStreamReader::Read(void * ptr,size_t size,size_t n)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778253"></a>

## CefStreamReader::Seek

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 122 · prototype

```
int CefStreamReader::Seek(int64_t offset,int whence)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778254"></a>

## CefStreamReader::Tell

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 128 · prototype

```
int64_t CefStreamReader::Tell()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778255"></a>

## CefStreamReader::Eof

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 134 · prototype

```
int CefStreamReader::Eof()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778256"></a>

## CefStreamReader::MayBlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 142 · prototype

```
bool CefStreamReader::MayBlock()
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778257"></a>

## CefWriteHandler::Write

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 156 · prototype

```
size_t CefWriteHandler::Write(const void * ptr,size_t size,size_t n)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778258"></a>

## CefWriteHandler::Seek

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 164 · prototype

```
int CefWriteHandler::Seek(int64_t offset,int whence)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778259"></a>

## CefWriteHandler::Tell

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 170 · prototype

```
int64_t CefWriteHandler::Tell()
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778260"></a>

## CefWriteHandler::Flush

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 176 · prototype

```
int CefWriteHandler::Flush()
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778261"></a>

## CefWriteHandler::MayBlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 184 · prototype

```
bool CefWriteHandler::MayBlock()
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778262"></a>

## CefStreamWriter::CreateForFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 198 · prototype

```
CefRefPtr<CefStreamWriter> CefStreamWriter::CreateForFile(const CefString & fileName)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778263"></a>

## CefStreamWriter::CreateForHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 203 · prototype

```
CefRefPtr<CefStreamWriter> CefStreamWriter::CreateForHandler(CefRefPtr<CefWriteHandler> handler)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778264"></a>

## CefStreamWriter::Write

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 210 · prototype

```
size_t CefStreamWriter::Write(const void * ptr,size_t size,size_t n)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778265"></a>

## CefStreamWriter::Seek

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 218 · prototype

```
int CefStreamWriter::Seek(int64_t offset,int whence)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778266"></a>

## CefStreamWriter::Tell

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 224 · prototype

```
int64_t CefStreamWriter::Tell()
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778267"></a>

## CefStreamWriter::Flush

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 230 · prototype

```
int CefStreamWriter::Flush()
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778268"></a>

## CefStreamWriter::MayBlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_stream.h, строка 238 · prototype

```
bool CefStreamWriter::MayBlock()
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778269"></a>

## CefStringVisitor::Visit

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_string_visitor.h, строка 52 · prototype

```
void CefStringVisitor::Visit(const CefString & string)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778270"></a>

## CefTask::Execute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task.h, строка 59 · prototype

```
void CefTask::Execute()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778271"></a>

## CefTaskRunner::GetForCurrentThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task.h, строка 80 · prototype

```
CefRefPtr<CefTaskRunner> CefTaskRunner::GetForCurrentThread()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778272"></a>

## CefTaskRunner::GetForThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task.h, строка 86 · prototype

```
CefRefPtr<CefTaskRunner> CefTaskRunner::GetForThread(CefThreadId threadId)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778273"></a>

## CefTaskRunner::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task.h, строка 93 · prototype

```
bool CefTaskRunner::IsSame(CefRefPtr<CefTaskRunner> that)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778274"></a>

## CefTaskRunner::BelongsToCurrentThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task.h, строка 99 · prototype

```
bool CefTaskRunner::BelongsToCurrentThread()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778275"></a>

## CefTaskRunner::BelongsToThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task.h, строка 105 · prototype

```
bool CefTaskRunner::BelongsToThread(CefThreadId threadId)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778276"></a>

## CefTaskRunner::PostTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task.h, строка 112 · prototype

```
bool CefTaskRunner::PostTask(CefRefPtr<CefTask> task)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778277"></a>

## CefTaskRunner::PostDelayedTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task.h, строка 121 · prototype

```
bool CefTaskRunner::PostDelayedTask(CefRefPtr<CefTask> task,int64_t delay_ms)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778278"></a>

## CefCurrentlyOn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task.h, строка 129 · prototype

```
bool CefCurrentlyOn(CefThreadId threadId)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778279"></a>

## CefPostTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task.h, строка 136 · prototype

```
bool CefPostTask(CefThreadId threadId,CefRefPtr<CefTask> task)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778280"></a>

## CefPostDelayedTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task.h, строка 144 · prototype

```
bool CefPostDelayedTask(CefThreadId threadId,CefRefPtr<CefTask> task,int64_t delay_ms)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778281"></a>

## CefTaskManager::GetTaskManager

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task_manager.h, строка 60 · prototype

```
CefRefPtr<CefTaskManager> CefTaskManager::GetTaskManager()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778282"></a>

## CefTaskManager::GetTasksCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task_manager.h, строка 67 · prototype

```
size_t CefTaskManager::GetTasksCount()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778283"></a>

## CefTaskManager::GetTaskIdsList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task_manager.h, строка 80 · prototype

```
bool CefTaskManager::GetTaskIdsList(TaskIdList & task_ids)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778284"></a>

## CefTaskManager::GetTaskInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task_manager.h, строка 89 · prototype

```
bool CefTaskManager::GetTaskInfo(int64_t task_id,CefTaskInfo & info)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778285"></a>

## CefTaskManager::KillTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task_manager.h, строка 97 · prototype

```
bool CefTaskManager::KillTask(int64_t task_id)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778286"></a>

## CefTaskManager::GetTaskIdForBrowserId

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_task_manager.h, строка 106 · prototype

```
int64_t CefTaskManager::GetTaskIdForBrowserId(int browser_id)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778287"></a>

## CefThread::CreateThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_thread.h, строка 71 · prototype

```
CefRefPtr<CefThread> CefThread::CreateThread(const CefString & display_name,cef_thread_priority_t priority,cef_message_loop_type_t message_loop_type,bool stoppable,cef_com_init_mode_t com_init_mode)
```

Комментарий исходника

```
--cef(optional_param=display_name)--
```

<a id="sym-1778288"></a>

## CefThread::CreateThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_thread.h, строка 82 · function

```
CefRefPtr<CefThread> CefThread::CreateThread(const CefString & display_name)
```

Возвращает результат CreateThread с аргументами display_name, TP_NORMAL, ML_TYPE_DEFAULT, true, COM_INIT_MODE_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
83 Возвращает CreateThread(display_name, TP_NORMAL, ML_TYPE_DEFAULT, true, COM_INIT_MODE_NONE)
```

<a id="sym-1778289"></a>

## CefThread::GetTaskRunner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_thread.h, строка 92 · prototype

```
CefRefPtr<CefTaskRunner> CefThread::GetTaskRunner()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778290"></a>

## CefThread::GetPlatformThreadId

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_thread.h, строка 99 · prototype

```
cef_platform_thread_id_t CefThread::GetPlatformThreadId()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778291"></a>

## CefThread::Stop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_thread.h, строка 107 · prototype

```
void CefThread::Stop()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778292"></a>

## CefThread::IsRunning

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_thread.h, строка 114 · prototype

```
bool CefThread::IsRunning()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778293"></a>

## CefEndTracingCallback::OnEndTracingComplete

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_trace.h, строка 60 · prototype

```
void CefEndTracingCallback::OnEndTracingComplete(const CefString & tracing_file)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778294"></a>

## CefBeginTracing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_trace.h, строка 83 · prototype

```
bool CefBeginTracing(const CefString & categories,CefRefPtr<CefCompletionCallback> callback)
```

Комментарий исходника

```
--cef(optional_param=categories,optional_param=callback)--
```

<a id="sym-1778295"></a>

## CefEndTracing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_trace.h, строка 100 · prototype

```
bool CefEndTracing(const CefString & tracing_file,CefRefPtr<CefEndTracingCallback> callback)
```

Комментарий исходника

```
--cef(optional_param=tracing_file,optional_param=callback)--
```

<a id="sym-1778296"></a>

## CefNowFromSystemTraceTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_trace.h, строка 109 · prototype

```
int64_t CefNowFromSystemTraceTime()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778297"></a>

## CefUnresponsiveProcessCallback::Wait

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_unresponsive_process_callback.h, строка 53 · prototype

```
void CefUnresponsiveProcessCallback::Wait()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778298"></a>

## CefUnresponsiveProcessCallback::Terminate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_unresponsive_process_callback.h, строка 59 · prototype

```
void CefUnresponsiveProcessCallback::Terminate()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778299"></a>

## CefURLRequest::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_urlrequest.h, строка 78 · prototype

```
CefRefPtr<CefURLRequest> CefURLRequest::Create(CefRefPtr<CefRequest> request,CefRefPtr<CefURLRequestClient> client,CefRefPtr<CefRequestContext> request_context)
```

Комментарий исходника

```
--cef(optional_param=request_context)--
```

<a id="sym-1778300"></a>

## CefURLRequest::GetRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_urlrequest.h, строка 88 · prototype

```
CefRefPtr<CefRequest> CefURLRequest::GetRequest()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778301"></a>

## CefURLRequest::GetClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_urlrequest.h, строка 94 · prototype

```
CefRefPtr<CefURLRequestClient> CefURLRequest::GetClient()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778302"></a>

## CefURLRequest::GetRequestStatus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_urlrequest.h, строка 100 · prototype

```
Status CefURLRequest::GetRequestStatus()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778303"></a>

## CefURLRequest::GetRequestError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_urlrequest.h, строка 107 · prototype

```
ErrorCode CefURLRequest::GetRequestError()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778304"></a>

## CefURLRequest::GetResponse

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_urlrequest.h, строка 115 · prototype

```
CefRefPtr<CefResponse> CefURLRequest::GetResponse()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778305"></a>

## CefURLRequest::ResponseWasCached

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_urlrequest.h, строка 122 · prototype

```
bool CefURLRequest::ResponseWasCached()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778306"></a>

## CefURLRequest::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_urlrequest.h, строка 128 · prototype

```
void CefURLRequest::Cancel()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778307"></a>

## CefURLRequestClient::OnRequestComplete

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_urlrequest.h, строка 145 · prototype

```
void CefURLRequestClient::OnRequestComplete(CefRefPtr<CefURLRequest> request)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778308"></a>

## CefURLRequestClient::OnUploadProgress

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_urlrequest.h, строка 154 · prototype

```
void CefURLRequestClient::OnUploadProgress(CefRefPtr<CefURLRequest> request,int64_t current,int64_t total)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778309"></a>

## CefURLRequestClient::OnDownloadProgress

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_urlrequest.h, строка 164 · prototype

```
void CefURLRequestClient::OnDownloadProgress(CefRefPtr<CefURLRequest> request,int64_t current,int64_t total)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778310"></a>

## CefURLRequestClient::OnDownloadData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_urlrequest.h, строка 174 · prototype

```
void CefURLRequestClient::OnDownloadData(CefRefPtr<CefURLRequest> request,const void * data,size_t data_length)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778311"></a>

## CefURLRequestClient::GetAuthCredentials

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_urlrequest.h, строка 190 · prototype

```
bool CefURLRequestClient::GetAuthCredentials(bool isProxy,const CefString & host,int port,const CefString & realm,const CefString & scheme,CefRefPtr<CefAuthCallback> callback)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778312"></a>

## CefRegisterExtension

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 114 · prototype

```
bool CefRegisterExtension(const CefString & extension_name,const CefString & javascript_code,CefRefPtr<CefV8Handler> handler)
```

Комментарий исходника

```
--cef(optional_param=handler)--
```

<a id="sym-1778313"></a>

## CefV8Context::GetCurrentContext

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 132 · prototype

```
CefRefPtr<CefV8Context> CefV8Context::GetCurrentContext()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778314"></a>

## CefV8Context::GetEnteredContext

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 138 · prototype

```
CefRefPtr<CefV8Context> CefV8Context::GetEnteredContext()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778315"></a>

## CefV8Context::InContext

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 144 · prototype

```
bool CefV8Context::InContext()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778316"></a>

## CefV8Context::GetTaskRunner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 152 · prototype

```
CefRefPtr<CefTaskRunner> CefV8Context::GetTaskRunner()
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778317"></a>

## CefV8Context::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 160 · prototype

```
bool CefV8Context::IsValid()
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778318"></a>

## CefV8Context::GetBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 167 · prototype

```
CefRefPtr<CefBrowser> CefV8Context::GetBrowser()
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778319"></a>

## CefV8Context::GetFrame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 174 · prototype

```
CefRefPtr<CefFrame> CefV8Context::GetFrame()
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778320"></a>

## CefV8Context::GetGlobal

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 181 · prototype

```
CefRefPtr<CefV8Value> CefV8Context::GetGlobal()
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778321"></a>

## CefV8Context::Enter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 191 · prototype

```
bool CefV8Context::Enter()
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778322"></a>

## CefV8Context::Exit

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 198 · prototype

```
bool CefV8Context::Exit()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778323"></a>

## CefV8Context::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 205 · prototype

```
bool CefV8Context::IsSame(CefRefPtr<CefV8Context> that)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778324"></a>

## CefV8Context::Eval

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 216 · prototype

```
bool CefV8Context::Eval(const CefString & code,const CefString & script_url,int start_line,CefRefPtr<CefV8Value> & retval,CefRefPtr<CefV8Exception> & exception)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778325"></a>

## CefV8Handler::Execute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 241 · prototype

```
bool CefV8Handler::Execute(const CefString & name,CefRefPtr<CefV8Value> object,const CefV8ValueList & arguments,CefRefPtr<CefV8Value> & retval,CefString & exception)
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778326"></a>

## CefV8Accessor::Get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 264 · prototype

```
bool CefV8Accessor::Get(const CefString & name,const CefRefPtr<CefV8Value> object,CefRefPtr<CefV8Value> & retval,CefString & exception)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778327"></a>

## CefV8Accessor::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 277 · prototype

```
bool CefV8Accessor::Set(const CefString & name,const CefRefPtr<CefV8Value> object,const CefRefPtr<CefV8Value> value,CefString & exception)
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778328"></a>

## CefV8Interceptor::Get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 304 · prototype

```
bool CefV8Interceptor::Get(const CefString & name,const CefRefPtr<CefV8Value> object,CefRefPtr<CefV8Value> & retval,CefString & exception)
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778329"></a>

## CefV8Interceptor::Get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 318 · prototype

```
bool CefV8Interceptor::Get(int index,const CefRefPtr<CefV8Value> object,CefRefPtr<CefV8Value> & retval,CefString & exception)
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778330"></a>

## CefV8Interceptor::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 332 · prototype

```
bool CefV8Interceptor::Set(const CefString & name,const CefRefPtr<CefV8Value> object,const CefRefPtr<CefV8Value> value,CefString & exception)
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778331"></a>

## CefV8Interceptor::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 345 · prototype

```
bool CefV8Interceptor::Set(int index,const CefRefPtr<CefV8Value> object,const CefRefPtr<CefV8Value> value,CefString & exception)
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778332"></a>

## CefV8Exception::GetMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 362 · prototype

```
CefString CefV8Exception::GetMessage()
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778333"></a>

## CefV8Exception::GetSourceLine

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 368 · prototype

```
CefString CefV8Exception::GetSourceLine()
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778334"></a>

## CefV8Exception::GetScriptResourceName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 375 · prototype

```
CefString CefV8Exception::GetScriptResourceName()
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778335"></a>

## CefV8Exception::GetLineNumber

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 382 · prototype

```
int CefV8Exception::GetLineNumber()
```

Явное объявление · строки 382–382

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778336"></a>

## CefV8Exception::GetStartPosition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 389 · prototype

```
int CefV8Exception::GetStartPosition()
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778337"></a>

## CefV8Exception::GetEndPosition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 396 · prototype

```
int CefV8Exception::GetEndPosition()
```

Явное объявление · строки 396–396

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778338"></a>

## CefV8Exception::GetStartColumn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 403 · prototype

```
int CefV8Exception::GetStartColumn()
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778339"></a>

## CefV8Exception::GetEndColumn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 410 · prototype

```
int CefV8Exception::GetEndColumn()
```

Явное объявление · строки 410–410

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778340"></a>

## CefV8ArrayBufferReleaseCallback::ReleaseBuffer

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 425 · prototype

```
void CefV8ArrayBufferReleaseCallback::ReleaseBuffer(void * buffer)
```

Явное объявление · строки 425–425

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778341"></a>

## CefV8Value::CreateUndefined

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 444 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::CreateUndefined()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778342"></a>

## CefV8Value::CreateNull

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 450 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::CreateNull()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778343"></a>

## CefV8Value::CreateBool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 456 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::CreateBool(bool value)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778344"></a>

## CefV8Value::CreateInt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 462 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::CreateInt(int32_t value)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778345"></a>

## CefV8Value::CreateUInt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 468 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::CreateUInt(uint32_t value)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778346"></a>

## CefV8Value::CreateDouble

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 474 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::CreateDouble(double value)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778347"></a>

## CefV8Value::CreateDate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 483 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::CreateDate(CefBaseTime date)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778348"></a>

## CefV8Value::CreateString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 489 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::CreateString(const CefString & value)
```

Комментарий исходника

```
--cef(optional_param=value)--
```

<a id="sym-1778349"></a>

## CefV8Value::CreateObject

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 499 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::CreateObject(CefRefPtr<CefV8Accessor> accessor,CefRefPtr<CefV8Interceptor> interceptor)
```

Комментарий исходника

```
--cef(optional_param=accessor, optional_param=interceptor)--
```

<a id="sym-1778350"></a>

## CefV8Value::CreateArray

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 511 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::CreateArray(int length)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778351"></a>

## CefV8Value::CreateArrayBuffer

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 526 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::CreateArrayBuffer(void * buffer,size_t length,CefRefPtr<CefV8ArrayBufferReleaseCallback> release_callback)
```

Комментарий исходника

```
--cef(optional_param=buffer)--
```

<a id="sym-1778352"></a>

## CefV8Value::CreateArrayBufferWithCopy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 540 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::CreateArrayBufferWithCopy(void * buffer,size_t length)
```

Комментарий исходника

```
--cef(optional_param=buffer)--
```

<a id="sym-1778353"></a>

## CefV8Value::CreateFunction

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 550 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::CreateFunction(const CefString & name,CefRefPtr<CefV8Handler> handler)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778354"></a>

## CefV8Value::CreatePromise

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 560 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::CreatePromise()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778355"></a>

## CefV8Value::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 568 · prototype

```
bool CefV8Value::IsValid()
```

Явное объявление · строки 568–568

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778356"></a>

## CefV8Value::IsUndefined

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 574 · prototype

```
bool CefV8Value::IsUndefined()
```

Явное объявление · строки 574–574

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778357"></a>

## CefV8Value::IsNull

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 580 · prototype

```
bool CefV8Value::IsNull()
```

Явное объявление · строки 580–580

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778358"></a>

## CefV8Value::IsBool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 586 · prototype

```
bool CefV8Value::IsBool()
```

Явное объявление · строки 586–586

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778359"></a>

## CefV8Value::IsInt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 592 · prototype

```
bool CefV8Value::IsInt()
```

Явное объявление · строки 592–592

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778360"></a>

## CefV8Value::IsUInt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 598 · prototype

```
bool CefV8Value::IsUInt()
```

Явное объявление · строки 598–598

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778361"></a>

## CefV8Value::IsDouble

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 604 · prototype

```
bool CefV8Value::IsDouble()
```

Явное объявление · строки 604–604

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778362"></a>

## CefV8Value::IsDate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 610 · prototype

```
bool CefV8Value::IsDate()
```

Явное объявление · строки 610–610

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778363"></a>

## CefV8Value::IsString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 616 · prototype

```
bool CefV8Value::IsString()
```

Явное объявление · строки 616–616

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778364"></a>

## CefV8Value::IsObject

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 622 · prototype

```
bool CefV8Value::IsObject()
```

Явное объявление · строки 622–622

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778365"></a>

## CefV8Value::IsArray

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 628 · prototype

```
bool CefV8Value::IsArray()
```

Явное объявление · строки 628–628

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778366"></a>

## CefV8Value::IsArrayBuffer

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 634 · prototype

```
bool CefV8Value::IsArrayBuffer()
```

Явное объявление · строки 634–634

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778367"></a>

## CefV8Value::IsFunction

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 640 · prototype

```
bool CefV8Value::IsFunction()
```

Явное объявление · строки 640–640

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778368"></a>

## CefV8Value::IsPromise

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 646 · prototype

```
bool CefV8Value::IsPromise()
```

Явное объявление · строки 646–646

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778369"></a>

## CefV8Value::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 653 · prototype

```
bool CefV8Value::IsSame(CefRefPtr<CefV8Value> that)
```

Явное объявление · строки 653–653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778370"></a>

## CefV8Value::GetBoolValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 659 · prototype

```
bool CefV8Value::GetBoolValue()
```

Явное объявление · строки 659–659

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778371"></a>

## CefV8Value::GetIntValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 665 · prototype

```
int32_t CefV8Value::GetIntValue()
```

Явное объявление · строки 665–665

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778372"></a>

## CefV8Value::GetUIntValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 671 · prototype

```
uint32_t CefV8Value::GetUIntValue()
```

Явное объявление · строки 671–671

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778373"></a>

## CefV8Value::GetDoubleValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 677 · prototype

```
double CefV8Value::GetDoubleValue()
```

Явное объявление · строки 677–677

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778374"></a>

## CefV8Value::GetDateValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 683 · prototype

```
CefBaseTime CefV8Value::GetDateValue()
```

Явное объявление · строки 683–683

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778375"></a>

## CefV8Value::GetStringValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 689 · prototype

```
CefString CefV8Value::GetStringValue()
```

Явное объявление · строки 689–689

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778376"></a>

## CefV8Value::IsUserCreated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 699 · prototype

```
bool CefV8Value::IsUserCreated()
```

Явное объявление · строки 699–699

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778377"></a>

## CefV8Value::HasException

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 706 · prototype

```
bool CefV8Value::HasException()
```

Явное объявление · строки 706–706

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778378"></a>

## CefV8Value::GetException

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 713 · prototype

```
CefRefPtr<CefV8Exception> CefV8Value::GetException()
```

Явное объявление · строки 713–713

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778379"></a>

## CefV8Value::ClearException

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 719 · prototype

```
bool CefV8Value::ClearException()
```

Явное объявление · строки 719–719

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778380"></a>

## CefV8Value::WillRethrowExceptions

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 726 · prototype

```
bool CefV8Value::WillRethrowExceptions()
```

Явное объявление · строки 726–726

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778381"></a>

## CefV8Value::SetRethrowExceptions

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 736 · prototype

```
bool CefV8Value::SetRethrowExceptions(bool rethrow)
```

Явное объявление · строки 736–736

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778382"></a>

## CefV8Value::HasValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 742 · prototype

```
bool CefV8Value::HasValue(const CefString & key)
```

Явное объявление · строки 742–742

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778383"></a>

## CefV8Value::HasValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 748 · prototype

```
bool CefV8Value::HasValue(int index)
```

Явное объявление · строки 748–748

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778384"></a>

## CefV8Value::DeleteValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 757 · prototype

```
bool CefV8Value::DeleteValue(const CefString & key)
```

Явное объявление · строки 757–757

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778385"></a>

## CefV8Value::DeleteValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 766 · prototype

```
bool CefV8Value::DeleteValue(int index)
```

Явное объявление · строки 766–766

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778386"></a>

## CefV8Value::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 773 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::GetValue(const CefString & key)
```

Явное объявление · строки 773–773

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778387"></a>

## CefV8Value::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 780 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::GetValue(int index)
```

Явное объявление · строки 780–780

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778388"></a>

## CefV8Value::SetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 789 · prototype

```
bool CefV8Value::SetValue(const CefString & key,CefRefPtr<CefV8Value> value,PropertyAttribute attribute)
```

Явное объявление · строки 789–789

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778389"></a>

## CefV8Value::SetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 800 · prototype

```
bool CefV8Value::SetValue(int index,CefRefPtr<CefV8Value> value)
```

Явное объявление · строки 800–800

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778390"></a>

## CefV8Value::SetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 810 · prototype

```
bool CefV8Value::SetValue(const CefString & key,PropertyAttribute attribute)
```

Явное объявление · строки 810–810

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778391"></a>

## CefV8Value::GetKeys

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 817 · prototype

```
bool CefV8Value::GetKeys(std::vector<CefString> & keys)
```

Явное объявление · строки 817–817

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778392"></a>

## CefV8Value::SetUserData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 825 · prototype

```
bool CefV8Value::SetUserData(CefRefPtr<CefBaseRefCounted> user_data)
```

Явное объявление · строки 825–825

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778393"></a>

## CefV8Value::GetUserData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 831 · prototype

```
CefRefPtr<CefBaseRefCounted> CefV8Value::GetUserData()
```

Явное объявление · строки 831–831

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778394"></a>

## CefV8Value::GetExternallyAllocatedMemory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 838 · prototype

```
int CefV8Value::GetExternallyAllocatedMemory()
```

Явное объявление · строки 838–838

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778395"></a>

## CefV8Value::AdjustExternallyAllocatedMemory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 852 · prototype

```
int CefV8Value::AdjustExternallyAllocatedMemory(int change_in_bytes)
```

Явное объявление · строки 852–852

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778396"></a>

## CefV8Value::GetArrayLength

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 860 · prototype

```
int CefV8Value::GetArrayLength()
```

Явное объявление · строки 860–860

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778397"></a>

## CefV8Value::GetArrayBufferReleaseCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 870 · prototype

```
CefRefPtr<CefV8ArrayBufferReleaseCallback> CefV8Value::GetArrayBufferReleaseCallback()
```

Явное объявление · строки 870–870

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778398"></a>

## CefV8Value::NeuterArrayBuffer

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 879 · prototype

```
bool CefV8Value::NeuterArrayBuffer()
```

Явное объявление · строки 879–879

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778399"></a>

## CefV8Value::GetArrayBufferByteLength

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 885 · prototype

```
size_t CefV8Value::GetArrayBufferByteLength()
```

Явное объявление · строки 885–885

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778400"></a>

## CefV8Value::GetArrayBufferData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 893 · prototype

```
void * CefV8Value::GetArrayBufferData()
```

Явное объявление · строки 893–893

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778401"></a>

## CefV8Value::GetFunctionName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 901 · prototype

```
CefString CefV8Value::GetFunctionName()
```

Явное объявление · строки 901–901

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778402"></a>

## CefV8Value::GetFunctionHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 907 · prototype

```
CefRefPtr<CefV8Handler> CefV8Value::GetFunctionHandler()
```

Явное объявление · строки 907–907

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778403"></a>

## CefV8Value::ExecuteFunction

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 920 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::ExecuteFunction(CefRefPtr<CefV8Value> object,const CefV8ValueList & arguments)
```

Явное объявление · строки 920–920

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778404"></a>

## CefV8Value::ExecuteFunctionWithContext

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 933 · prototype

```
CefRefPtr<CefV8Value> CefV8Value::ExecuteFunctionWithContext(CefRefPtr<CefV8Context> context,CefRefPtr<CefV8Value> object,const CefV8ValueList & arguments)
```

Явное объявление · строки 933–933

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778405"></a>

## CefV8Value::ResolvePromise

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 949 · prototype

```
bool CefV8Value::ResolvePromise(CefRefPtr<CefV8Value> arg)
```

Явное объявление · строки 949–949

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778406"></a>

## CefV8Value::RejectPromise

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 959 · prototype

```
bool CefV8Value::RejectPromise(const CefString & errorMsg)
```

Явное объявление · строки 959–959

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778407"></a>

## CefV8StackTrace::GetCurrent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 977 · prototype

```
CefRefPtr<CefV8StackTrace> CefV8StackTrace::GetCurrent(int frame_limit)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778408"></a>

## CefV8StackTrace::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 985 · prototype

```
bool CefV8StackTrace::IsValid()
```

Явное объявление · строки 985–985

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778409"></a>

## CefV8StackTrace::GetFrameCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 991 · prototype

```
int CefV8StackTrace::GetFrameCount()
```

Явное объявление · строки 991–991

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778410"></a>

## CefV8StackTrace::GetFrame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 997 · prototype

```
CefRefPtr<CefV8StackFrame> CefV8StackTrace::GetFrame(int index)
```

Явное объявление · строки 997–997

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778411"></a>

## CefV8StackFrame::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 1016 · prototype

```
bool CefV8StackFrame::IsValid()
```

Явное объявление · строки 1016–1016

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778412"></a>

## CefV8StackFrame::GetScriptName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 1022 · prototype

```
CefString CefV8StackFrame::GetScriptName()
```

Явное объявление · строки 1022–1022

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778413"></a>

## CefV8StackFrame::GetScriptNameOrSourceURL

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 1030 · prototype

```
CefString CefV8StackFrame::GetScriptNameOrSourceURL()
```

Явное объявление · строки 1030–1030

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778414"></a>

## CefV8StackFrame::GetFunctionName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 1036 · prototype

```
CefString CefV8StackFrame::GetFunctionName()
```

Явное объявление · строки 1036–1036

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778415"></a>

## CefV8StackFrame::GetLineNumber

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 1042 · prototype

```
int CefV8StackFrame::GetLineNumber()
```

Явное объявление · строки 1042–1042

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778416"></a>

## CefV8StackFrame::GetColumn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 1049 · prototype

```
int CefV8StackFrame::GetColumn()
```

Явное объявление · строки 1049–1049

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778417"></a>

## CefV8StackFrame::IsEval

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 1055 · prototype

```
bool CefV8StackFrame::IsEval()
```

Явное объявление · строки 1055–1055

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778418"></a>

## CefV8StackFrame::IsConstructor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_v8.h, строка 1061 · prototype

```
bool CefV8StackFrame::IsConstructor()
```

Явное объявление · строки 1061–1061

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778419"></a>

## CefValue::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 63 · prototype

```
CefRefPtr<CefValue> CefValue::Create()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778420"></a>

## CefValue::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 74 · prototype

```
bool CefValue::IsValid()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778421"></a>

## CefValue::IsOwned

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 80 · prototype

```
bool CefValue::IsOwned()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778422"></a>

## CefValue::IsReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 87 · prototype

```
bool CefValue::IsReadOnly()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778423"></a>

## CefValue::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 95 · prototype

```
bool CefValue::IsSame(CefRefPtr<CefValue> that)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778424"></a>

## CefValue::IsEqual

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 102 · prototype

```
bool CefValue::IsEqual(CefRefPtr<CefValue> that)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778425"></a>

## CefValue::Copy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 108 · prototype

```
CefRefPtr<CefValue> CefValue::Copy()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778426"></a>

## CefValue::GetType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 114 · prototype

```
CefValueType CefValue::GetType()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778427"></a>

## CefValue::GetBool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 120 · prototype

```
bool CefValue::GetBool()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778428"></a>

## CefValue::GetInt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 126 · prototype

```
int CefValue::GetInt()
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778429"></a>

## CefValue::GetDouble

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 132 · prototype

```
double CefValue::GetDouble()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778430"></a>

## CefValue::GetString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 138 · prototype

```
CefString CefValue::GetString()
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778431"></a>

## CefValue::GetBinary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 149 · prototype

```
CefRefPtr<CefBinaryValue> CefValue::GetBinary()
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778432"></a>

## CefValue::GetDictionary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 160 · prototype

```
CefRefPtr<CefDictionaryValue> CefValue::GetDictionary()
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778433"></a>

## CefValue::GetList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 171 · prototype

```
CefRefPtr<CefListValue> CefValue::GetList()
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778434"></a>

## CefValue::SetNull

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 178 · prototype

```
bool CefValue::SetNull()
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778435"></a>

## CefValue::SetBool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 185 · prototype

```
bool CefValue::SetBool(bool value)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778436"></a>

## CefValue::SetInt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 192 · prototype

```
bool CefValue::SetInt(int value)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778437"></a>

## CefValue::SetDouble

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 199 · prototype

```
bool CefValue::SetDouble(double value)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778438"></a>

## CefValue::SetString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 206 · prototype

```
bool CefValue::SetString(const CefString & value)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778439"></a>

## CefValue::SetBinary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 214 · prototype

```
bool CefValue::SetBinary(CefRefPtr<CefBinaryValue> value)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778440"></a>

## CefValue::SetDictionary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 222 · prototype

```
bool CefValue::SetDictionary(CefRefPtr<CefDictionaryValue> value)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778441"></a>

## CefValue::SetList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 230 · prototype

```
bool CefValue::SetList(CefRefPtr<CefListValue> value)
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778442"></a>

## CefBinaryValue::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 244 · prototype

```
CefRefPtr<CefBinaryValue> CefBinaryValue::Create(const void * data,size_t data_size)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778443"></a>

## CefBinaryValue::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 253 · prototype

```
bool CefBinaryValue::IsValid()
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778444"></a>

## CefBinaryValue::IsOwned

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 259 · prototype

```
bool CefBinaryValue::IsOwned()
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778445"></a>

## CefBinaryValue::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 266 · prototype

```
bool CefBinaryValue::IsSame(CefRefPtr<CefBinaryValue> that)
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778446"></a>

## CefBinaryValue::IsEqual

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 273 · prototype

```
bool CefBinaryValue::IsEqual(CefRefPtr<CefBinaryValue> that)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778447"></a>

## CefBinaryValue::Copy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 280 · prototype

```
CefRefPtr<CefBinaryValue> CefBinaryValue::Copy()
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778448"></a>

## CefBinaryValue::GetRawData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 287 · prototype

```
const void * CefBinaryValue::GetRawData()
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778449"></a>

## CefBinaryValue::GetSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 293 · prototype

```
size_t CefBinaryValue::GetSize()
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778450"></a>

## CefBinaryValue::GetData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 300 · prototype

```
size_t CefBinaryValue::GetData(void * buffer,size_t buffer_size,size_t data_offset)
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778451"></a>

## CefDictionaryValue::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 318 · prototype

```
CefRefPtr<CefDictionaryValue> CefDictionaryValue::Create()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778452"></a>

## CefDictionaryValue::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 327 · prototype

```
bool CefDictionaryValue::IsValid()
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778453"></a>

## CefDictionaryValue::IsOwned

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 333 · prototype

```
bool CefDictionaryValue::IsOwned()
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778454"></a>

## CefDictionaryValue::IsReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 340 · prototype

```
bool CefDictionaryValue::IsReadOnly()
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778455"></a>

## CefDictionaryValue::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 348 · prototype

```
bool CefDictionaryValue::IsSame(CefRefPtr<CefDictionaryValue> that)
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778456"></a>

## CefDictionaryValue::IsEqual

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 355 · prototype

```
bool CefDictionaryValue::IsEqual(CefRefPtr<CefDictionaryValue> that)
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778457"></a>

## CefDictionaryValue::Copy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 362 · prototype

```
CefRefPtr<CefDictionaryValue> CefDictionaryValue::Copy(bool exclude_empty_children)
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778458"></a>

## CefDictionaryValue::GetSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 368 · prototype

```
size_t CefDictionaryValue::GetSize()
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778459"></a>

## CefDictionaryValue::Clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 374 · prototype

```
bool CefDictionaryValue::Clear()
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778460"></a>

## CefDictionaryValue::HasKey

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 380 · prototype

```
bool CefDictionaryValue::HasKey(const CefString & key)
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778461"></a>

## CefDictionaryValue::GetKeys

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 386 · prototype

```
bool CefDictionaryValue::GetKeys(KeyList & keys)
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778462"></a>

## CefDictionaryValue::Remove

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 393 · prototype

```
bool CefDictionaryValue::Remove(const CefString & key)
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778463"></a>

## CefDictionaryValue::GetType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 399 · prototype

```
CefValueType CefDictionaryValue::GetType(const CefString & key)
```

Явное объявление · строки 399–399

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778464"></a>

## CefDictionaryValue::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 409 · prototype

```
CefRefPtr<CefValue> CefDictionaryValue::GetValue(const CefString & key)
```

Явное объявление · строки 409–409

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778465"></a>

## CefDictionaryValue::GetBool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 415 · prototype

```
bool CefDictionaryValue::GetBool(const CefString & key)
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778466"></a>

## CefDictionaryValue::GetInt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 421 · prototype

```
int CefDictionaryValue::GetInt(const CefString & key)
```

Явное объявление · строки 421–421

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778467"></a>

## CefDictionaryValue::GetDouble

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 427 · prototype

```
double CefDictionaryValue::GetDouble(const CefString & key)
```

Явное объявление · строки 427–427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778468"></a>

## CefDictionaryValue::GetString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 433 · prototype

```
CefString CefDictionaryValue::GetString(const CefString & key)
```

Явное объявление · строки 433–433

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778469"></a>

## CefDictionaryValue::GetBinary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 440 · prototype

```
CefRefPtr<CefBinaryValue> CefDictionaryValue::GetBinary(const CefString & key)
```

Явное объявление · строки 440–440

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778470"></a>

## CefDictionaryValue::GetDictionary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 448 · prototype

```
CefRefPtr<CefDictionaryValue> CefDictionaryValue::GetDictionary(const CefString & key)
```

Явное объявление · строки 448–448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778471"></a>

## CefDictionaryValue::GetList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 456 · prototype

```
CefRefPtr<CefListValue> CefDictionaryValue::GetList(const CefString & key)
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778472"></a>

## CefDictionaryValue::SetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 467 · prototype

```
bool CefDictionaryValue::SetValue(const CefString & key,CefRefPtr<CefValue> value)
```

Явное объявление · строки 467–467

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778473"></a>

## CefDictionaryValue::SetNull

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 474 · prototype

```
bool CefDictionaryValue::SetNull(const CefString & key)
```

Явное объявление · строки 474–474

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778474"></a>

## CefDictionaryValue::SetBool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 481 · prototype

```
bool CefDictionaryValue::SetBool(const CefString & key,bool value)
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778475"></a>

## CefDictionaryValue::SetInt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 488 · prototype

```
bool CefDictionaryValue::SetInt(const CefString & key,int value)
```

Явное объявление · строки 488–488

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778476"></a>

## CefDictionaryValue::SetDouble

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 495 · prototype

```
bool CefDictionaryValue::SetDouble(const CefString & key,double value)
```

Явное объявление · строки 495–495

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778477"></a>

## CefDictionaryValue::SetString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 502 · prototype

```
bool CefDictionaryValue::SetString(const CefString & key,const CefString & value)
```

Явное объявление · строки 502–502

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778478"></a>

## CefDictionaryValue::SetBinary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 512 · prototype

```
bool CefDictionaryValue::SetBinary(const CefString & key,CefRefPtr<CefBinaryValue> value)
```

Явное объявление · строки 512–512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778479"></a>

## CefDictionaryValue::SetDictionary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 523 · prototype

```
bool CefDictionaryValue::SetDictionary(const CefString & key,CefRefPtr<CefDictionaryValue> value)
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778480"></a>

## CefDictionaryValue::SetList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 534 · prototype

```
bool CefDictionaryValue::SetList(const CefString & key,CefRefPtr<CefListValue> value)
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778481"></a>

## CefListValue::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 547 · prototype

```
CefRefPtr<CefListValue> CefListValue::Create()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778482"></a>

## CefListValue::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 556 · prototype

```
bool CefListValue::IsValid()
```

Явное объявление · строки 556–556

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778483"></a>

## CefListValue::IsOwned

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 562 · prototype

```
bool CefListValue::IsOwned()
```

Явное объявление · строки 562–562

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778484"></a>

## CefListValue::IsReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 569 · prototype

```
bool CefListValue::IsReadOnly()
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778485"></a>

## CefListValue::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 577 · prototype

```
bool CefListValue::IsSame(CefRefPtr<CefListValue> that)
```

Явное объявление · строки 577–577

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778486"></a>

## CefListValue::IsEqual

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 584 · prototype

```
bool CefListValue::IsEqual(CefRefPtr<CefListValue> that)
```

Явное объявление · строки 584–584

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778487"></a>

## CefListValue::Copy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 590 · prototype

```
CefRefPtr<CefListValue> CefListValue::Copy()
```

Явное объявление · строки 590–590

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778488"></a>

## CefListValue::SetSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 597 · prototype

```
bool CefListValue::SetSize(size_t size)
```

Явное объявление · строки 597–597

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778489"></a>

## CefListValue::GetSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 603 · prototype

```
size_t CefListValue::GetSize()
```

Явное объявление · строки 603–603

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778490"></a>

## CefListValue::Clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 609 · prototype

```
bool CefListValue::Clear()
```

Явное объявление · строки 609–609

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778491"></a>

## CefListValue::Remove

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 615 · prototype

```
bool CefListValue::Remove(size_t index)
```

Явное объявление · строки 615–615

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778492"></a>

## CefListValue::GetType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 621 · prototype

```
CefValueType CefListValue::GetType(size_t index)
```

Явное объявление · строки 621–621

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778493"></a>

## CefListValue::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 631 · prototype

```
CefRefPtr<CefValue> CefListValue::GetValue(size_t index)
```

Явное объявление · строки 631–631

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778494"></a>

## CefListValue::GetBool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 637 · prototype

```
bool CefListValue::GetBool(size_t index)
```

Явное объявление · строки 637–637

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778495"></a>

## CefListValue::GetInt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 643 · prototype

```
int CefListValue::GetInt(size_t index)
```

Явное объявление · строки 643–643

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778496"></a>

## CefListValue::GetDouble

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 649 · prototype

```
double CefListValue::GetDouble(size_t index)
```

Явное объявление · строки 649–649

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778497"></a>

## CefListValue::GetString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 655 · prototype

```
CefString CefListValue::GetString(size_t index)
```

Явное объявление · строки 655–655

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778498"></a>

## CefListValue::GetBinary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 662 · prototype

```
CefRefPtr<CefBinaryValue> CefListValue::GetBinary(size_t index)
```

Явное объявление · строки 662–662

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778499"></a>

## CefListValue::GetDictionary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 670 · prototype

```
CefRefPtr<CefDictionaryValue> CefListValue::GetDictionary(size_t index)
```

Явное объявление · строки 670–670

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778500"></a>

## CefListValue::GetList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 678 · prototype

```
CefRefPtr<CefListValue> CefListValue::GetList(size_t index)
```

Явное объявление · строки 678–678

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778501"></a>

## CefListValue::SetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 689 · prototype

```
bool CefListValue::SetValue(size_t index,CefRefPtr<CefValue> value)
```

Явное объявление · строки 689–689

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778502"></a>

## CefListValue::SetNull

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 696 · prototype

```
bool CefListValue::SetNull(size_t index)
```

Явное объявление · строки 696–696

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778503"></a>

## CefListValue::SetBool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 703 · prototype

```
bool CefListValue::SetBool(size_t index,bool value)
```

Явное объявление · строки 703–703

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778504"></a>

## CefListValue::SetInt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 710 · prototype

```
bool CefListValue::SetInt(size_t index,int value)
```

Явное объявление · строки 710–710

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778505"></a>

## CefListValue::SetDouble

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 717 · prototype

```
bool CefListValue::SetDouble(size_t index,double value)
```

Явное объявление · строки 717–717

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778506"></a>

## CefListValue::SetString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 724 · prototype

```
bool CefListValue::SetString(size_t index,const CefString & value)
```

Явное объявление · строки 724–724

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778507"></a>

## CefListValue::SetBinary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 734 · prototype

```
bool CefListValue::SetBinary(size_t index,CefRefPtr<CefBinaryValue> value)
```

Явное объявление · строки 734–734

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778508"></a>

## CefListValue::SetDictionary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 744 · prototype

```
bool CefListValue::SetDictionary(size_t index,CefRefPtr<CefDictionaryValue> value)
```

Явное объявление · строки 744–744

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778509"></a>

## CefListValue::SetList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_values.h, строка 755 · prototype

```
bool CefListValue::SetList(size_t index,CefRefPtr<CefListValue> value)
```

Явное объявление · строки 755–755

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778510"></a>

## cef_version_info

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_version.h, строка 73 · prototype

```
CEF_EXPORT int cef_version_info(int entry)
```

Комментарий исходника

```
Returns CEF version information for the libcef library. The |entry|
parameter describes which version component will be returned:
0 - CEF_VERSION_MAJOR
1 - CEF_VERSION_MINOR
2 - CEF_VERSION_PATCH
3 - CEF_COMMIT_NUMBER
4 - CHROME_VERSION_MAJOR
5 - CHROME_VERSION_MINOR
6 - CHROME_VERSION_BUILD
7 - CHROME_VERSION_PATCH
```

<a id="sym-1778511"></a>

## CefWaitableEvent::CreateWaitableEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_waitable_event.h, строка 65 · prototype

```
CefRefPtr<CefWaitableEvent> CefWaitableEvent::CreateWaitableEvent(bool automatic_reset,bool initially_signaled)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778512"></a>

## CefWaitableEvent::Reset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_waitable_event.h, строка 73 · prototype

```
void CefWaitableEvent::Reset()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778513"></a>

## CefWaitableEvent::Signal

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_waitable_event.h, строка 80 · prototype

```
void CefWaitableEvent::Signal()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778514"></a>

## CefWaitableEvent::IsSignaled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_waitable_event.h, строка 88 · prototype

```
bool CefWaitableEvent::IsSignaled()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778515"></a>

## CefWaitableEvent::Wait

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_waitable_event.h, строка 96 · prototype

```
void CefWaitableEvent::Wait()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778516"></a>

## CefWaitableEvent::TimedWait

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_waitable_event.h, строка 106 · prototype

```
bool CefWaitableEvent::TimedWait(int64_t max_ms)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778517"></a>

## CefX509CertPrincipal::GetDisplayName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 58 · prototype

```
CefString CefX509CertPrincipal::GetDisplayName()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778518"></a>

## CefX509CertPrincipal::GetCommonName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 64 · prototype

```
CefString CefX509CertPrincipal::GetCommonName()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778519"></a>

## CefX509CertPrincipal::GetLocalityName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 70 · prototype

```
CefString CefX509CertPrincipal::GetLocalityName()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778520"></a>

## CefX509CertPrincipal::GetStateOrProvinceName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 76 · prototype

```
CefString CefX509CertPrincipal::GetStateOrProvinceName()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778521"></a>

## CefX509CertPrincipal::GetCountryName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 82 · prototype

```
CefString CefX509CertPrincipal::GetCountryName()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778522"></a>

## CefX509CertPrincipal::GetOrganizationNames

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 88 · prototype

```
void CefX509CertPrincipal::GetOrganizationNames(std::vector<CefString> & names)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778523"></a>

## CefX509CertPrincipal::GetOrganizationUnitNames

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 94 · prototype

```
void CefX509CertPrincipal::GetOrganizationUnitNames(std::vector<CefString> & names)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778524"></a>

## CefX509Certificate::GetSubject

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 111 · prototype

```
CefRefPtr<CefX509CertPrincipal> CefX509Certificate::GetSubject()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778525"></a>

## CefX509Certificate::GetIssuer

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 117 · prototype

```
CefRefPtr<CefX509CertPrincipal> CefX509Certificate::GetIssuer()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778526"></a>

## CefX509Certificate::GetSerialNumber

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 124 · prototype

```
CefRefPtr<CefBinaryValue> CefX509Certificate::GetSerialNumber()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778527"></a>

## CefX509Certificate::GetValidStart

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 131 · prototype

```
CefBaseTime CefX509Certificate::GetValidStart()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778528"></a>

## CefX509Certificate::GetValidExpiry

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 138 · prototype

```
CefBaseTime CefX509Certificate::GetValidExpiry()
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778529"></a>

## CefX509Certificate::GetDEREncoded

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 144 · prototype

```
CefRefPtr<CefBinaryValue> CefX509Certificate::GetDEREncoded()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778530"></a>

## CefX509Certificate::GetPEMEncoded

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 150 · prototype

```
CefRefPtr<CefBinaryValue> CefX509Certificate::GetPEMEncoded()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778531"></a>

## CefX509Certificate::GetIssuerChainSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 157 · prototype

```
size_t CefX509Certificate::GetIssuerChainSize()
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778532"></a>

## CefX509Certificate::GetDEREncodedIssuerChain

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 165 · prototype

```
void CefX509Certificate::GetDEREncodedIssuerChain(IssuerChainBinaryList & chain)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778533"></a>

## CefX509Certificate::GetPEMEncodedIssuerChain

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_x509_certificate.h, строка 173 · prototype

```
void CefX509Certificate::GetPEMEncodedIssuerChain(IssuerChainBinaryList & chain)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778534"></a>

## CefXmlReader::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 60 · prototype

```
CefRefPtr<CefXmlReader> CefXmlReader::Create(CefRefPtr<CefStreamReader> stream,EncodingType encodingType,const CefString & URI)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778535"></a>

## CefXmlReader::MoveToNextNode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 70 · prototype

```
bool CefXmlReader::MoveToNextNode()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778536"></a>

## CefXmlReader::Close

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 77 · prototype

```
bool CefXmlReader::Close()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778537"></a>

## CefXmlReader::HasError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 83 · prototype

```
bool CefXmlReader::HasError()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778538"></a>

## CefXmlReader::GetError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 89 · prototype

```
CefString CefXmlReader::GetError()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778539"></a>

## CefXmlReader::GetType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 98 · prototype

```
NodeType CefXmlReader::GetType()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778540"></a>

## CefXmlReader::GetDepth

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 104 · prototype

```
int CefXmlReader::GetDepth()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778541"></a>

## CefXmlReader::GetLocalName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 111 · prototype

```
CefString CefXmlReader::GetLocalName()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778542"></a>

## CefXmlReader::GetPrefix

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 118 · prototype

```
CefString CefXmlReader::GetPrefix()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778543"></a>

## CefXmlReader::GetQualifiedName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 125 · prototype

```
CefString CefXmlReader::GetQualifiedName()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778544"></a>

## CefXmlReader::GetNamespaceURI

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 132 · prototype

```
CefString CefXmlReader::GetNamespaceURI()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778545"></a>

## CefXmlReader::GetBaseURI

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 139 · prototype

```
CefString CefXmlReader::GetBaseURI()
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778546"></a>

## CefXmlReader::GetXmlLang

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 146 · prototype

```
CefString CefXmlReader::GetXmlLang()
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778547"></a>

## CefXmlReader::IsEmptyElement

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 153 · prototype

```
bool CefXmlReader::IsEmptyElement()
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778548"></a>

## CefXmlReader::HasValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 159 · prototype

```
bool CefXmlReader::HasValue()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778549"></a>

## CefXmlReader::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 165 · prototype

```
CefString CefXmlReader::GetValue()
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778550"></a>

## CefXmlReader::HasAttributes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 171 · prototype

```
bool CefXmlReader::HasAttributes()
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778551"></a>

## CefXmlReader::GetAttributeCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 177 · prototype

```
size_t CefXmlReader::GetAttributeCount()
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778552"></a>

## CefXmlReader::GetAttribute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 183 · prototype

```
CefString CefXmlReader::GetAttribute(int index)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778553"></a>

## CefXmlReader::GetAttribute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 189 · prototype

```
CefString CefXmlReader::GetAttribute(const CefString & qualifiedName)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778554"></a>

## CefXmlReader::GetAttribute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 196 · prototype

```
CefString CefXmlReader::GetAttribute(const CefString & localName,const CefString & namespaceURI)
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778555"></a>

## CefXmlReader::GetInnerXml

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 203 · prototype

```
CefString CefXmlReader::GetInnerXml()
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778556"></a>

## CefXmlReader::GetOuterXml

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 209 · prototype

```
CefString CefXmlReader::GetOuterXml()
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778557"></a>

## CefXmlReader::GetLineNumber

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 215 · prototype

```
int CefXmlReader::GetLineNumber()
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778558"></a>

## CefXmlReader::MoveToAttribute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 227 · prototype

```
bool CefXmlReader::MoveToAttribute(int index)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778559"></a>

## CefXmlReader::MoveToAttribute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 234 · prototype

```
bool CefXmlReader::MoveToAttribute(const CefString & qualifiedName)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778560"></a>

## CefXmlReader::MoveToAttribute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 241 · prototype

```
bool CefXmlReader::MoveToAttribute(const CefString & localName,const CefString & namespaceURI)
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778561"></a>

## CefXmlReader::MoveToFirstAttribute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 249 · prototype

```
bool CefXmlReader::MoveToFirstAttribute()
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778562"></a>

## CefXmlReader::MoveToNextAttribute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 256 · prototype

```
bool CefXmlReader::MoveToNextAttribute()
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778563"></a>

## CefXmlReader::MoveToCarryingElement

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_xml_reader.h, строка 263 · prototype

```
bool CefXmlReader::MoveToCarryingElement()
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778564"></a>

## CefZipReader::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_zip_reader.h, строка 56 · prototype

```
CefRefPtr<CefZipReader> CefZipReader::Create(CefRefPtr<CefStreamReader> stream)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778565"></a>

## CefZipReader::MoveToFirstFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_zip_reader.h, строка 63 · prototype

```
bool CefZipReader::MoveToFirstFile()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778566"></a>

## CefZipReader::MoveToNextFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_zip_reader.h, строка 70 · prototype

```
bool CefZipReader::MoveToNextFile()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778567"></a>

## CefZipReader::MoveToFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_zip_reader.h, строка 78 · prototype

```
bool CefZipReader::MoveToFile(const CefString & fileName,bool caseSensitive)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778568"></a>

## CefZipReader::Close

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_zip_reader.h, строка 85 · prototype

```
bool CefZipReader::Close()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778569"></a>

## CefZipReader::GetFileName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_zip_reader.h, строка 93 · prototype

```
CefString CefZipReader::GetFileName()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778570"></a>

## CefZipReader::GetFileSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_zip_reader.h, строка 99 · prototype

```
int64_t CefZipReader::GetFileSize()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778571"></a>

## CefZipReader::GetFileLastModified

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_zip_reader.h, строка 105 · prototype

```
CefBaseTime CefZipReader::GetFileLastModified()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778572"></a>

## CefZipReader::OpenFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_zip_reader.h, строка 112 · prototype

```
bool CefZipReader::OpenFile(const CefString & password)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778573"></a>

## CefZipReader::CloseFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_zip_reader.h, строка 118 · prototype

```
bool CefZipReader::CloseFile()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778574"></a>

## CefZipReader::ReadFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_zip_reader.h, строка 125 · prototype

```
int CefZipReader::ReadFile(void * buffer,size_t bufferSize)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778575"></a>

## CefZipReader::Tell

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_zip_reader.h, строка 131 · prototype

```
int64_t CefZipReader::Tell()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778576"></a>

## CefZipReader::Eof

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/cef_zip_reader.h, строка 137 · prototype

```
bool CefZipReader::Eof()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778577"></a>

## cef_run_winmain_with_preferred_stack_size

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_app_win.h, строка 80 · prototype

```
CEF_EXPORT int cef_run_winmain_with_preferred_stack_size(wWinMainPtr wWinMain,HINSTANCE hInstance,LPWSTR lpCmdLine,int nCmdShow)
```

Комментарий исходника

```

Run the main thread on 32-bit Windows using a fiber with the preferred 4MiB
stack size. This function must be called at the top of the executable entry
point function (`main()` or `wWinMain()`). It is used in combination with
the initial stack size of 0.5MiB configured via the `/STACK:0x80000` linker
flag on executable targets. This saves significant memory on threads (like
those in the Windows thread pool, and others) whose stack size can only be
controlled via the linker flag.

CEF's main thread needs at least a 1.5 MiB stack size in order to avoid
stack overflow crashes. However, if this is set in the PE file then other
threads get this size as well, leading to address-space exhaustion in 32-bit
CEF. This function uses fibers to switch the main thread to a 4 MiB stack
(roughly the same effective size as the 64-bit build's 8 MiB stack) before
running any other code.

Choose the function variant that matches the entry point function type used
by the executable. Reusing the entry point minimizes confusion when
examining call stacks in crash reports.

If this function is already running on the fiber it will return -1
immediately, meaning that execution should proceed with the remainder of the
entry point function. Otherwise, this function will block until the entry
point function has completed execution on the fiber and then return a result
>= 0, meaning that the entry point function should return the result
immediately without proceeding with execution.
```

<a id="sym-1778578"></a>

## cef_run_main_with_preferred_stack_size

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_app_win.h, строка 84 · prototype

```
CEF_EXPORT int cef_run_main_with_preferred_stack_size(mainPtr main,int argc,char * argv[])
```

Реализация для этой записи пока не установлена.

<a id="sym-1778579"></a>

## cef_set_osmodal_loop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_app_win.h, строка 93 · prototype

```
CEF_EXPORT void cef_set_osmodal_loop(int osModalLoop)
```

Комментарий исходника

```

Set to true (1) before calling Windows APIs like TrackPopupMenu that enter a
modal message loop. Set to false (0) after exiting the modal message loop.
```

<a id="sym-1778580"></a>

## cef_dump_without_crashing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_dump_without_crashing_internal.h, строка 51 · prototype

```
CEF_EXPORT int cef_dump_without_crashing(long long mseconds_between_dumps,const char * function_name,const char * file_name,int line_number)
```

Комментарий исходника

```

cef_dump_without_crashing allows for capturing crash dumps in a throttled
manner. This function should only be called after CefInitialize has been
successfully called. For detailed behavior, usage instructions, and
considerations, refer to the documentation of DumpWithoutCrashing in
base/debug/dump_without_crashing.h.
```

<a id="sym-1778581"></a>

## cef_dump_without_crashing_unthrottled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_dump_without_crashing_internal.h, строка 62 · prototype

```
CEF_EXPORT int cef_dump_without_crashing_unthrottled()
```

Комментарий исходника

```

cef_dump_without_crashing_unthrottled allows for capturing crash dumps
without any throttling constraints. This function should also only be called
after CefInitialize has been successfully called. For detailed behavior,
usage instructions, and considerations, refer to the documentation of
DumpWithoutCrashingUnthrottled in base/debug/dump_without_crashing.h.
```

<a id="sym-1778582"></a>

## cef_get_min_log_level

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_logging_internal.h, строка 47 · prototype

```
CEF_EXPORT int cef_get_min_log_level(void)
```

Комментарий исходника

```

Gets the current log level.
```

<a id="sym-1778583"></a>

## cef_get_vlog_level

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_logging_internal.h, строка 53 · prototype

```
CEF_EXPORT int cef_get_vlog_level(const char * file_start,size_t N)
```

Комментарий исходника

```

Gets the current vlog level for the given file (usually taken from
__FILE__). Note that |N| is the size *with* the null terminator.
```

<a id="sym-1778584"></a>

## cef_log

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_logging_internal.h, строка 59 · prototype

```
CEF_EXPORT void cef_log(const char * file,int line,int severity,const char * message)
```

Комментарий исходника

```

Add a log message. See the LogSeverity defines for supported |severity|
values.
```

<a id="sym-1778585"></a>

## cef_string_list_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_list.h, строка 49 · prototype

```
CEF_EXPORT cef_string_list_t cef_string_list_alloc(void)
```

Комментарий исходника

```

Allocate a new string map.
```

<a id="sym-1778586"></a>

## cef_string_list_size

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_list.h, строка 54 · prototype

```
CEF_EXPORT size_t cef_string_list_size(cef_string_list_t list)
```

Комментарий исходника

```

Return the number of elements in the string list.
```

<a id="sym-1778587"></a>

## cef_string_list_value

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_list.h, строка 60 · prototype

```
CEF_EXPORT int cef_string_list_value(cef_string_list_t list,size_t index,cef_string_t * value)
```

Комментарий исходника

```

Retrieve the value at the specified zero-based string list index. Returns
true (1) if the value was successfully retrieved.
```

<a id="sym-1778588"></a>

## cef_string_list_append

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_list.h, строка 67 · prototype

```
CEF_EXPORT void cef_string_list_append(cef_string_list_t list,const cef_string_t * value)
```

Комментарий исходника

```

Append a new value at the end of the string list.
```

<a id="sym-1778589"></a>

## cef_string_list_clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_list.h, строка 73 · prototype

```
CEF_EXPORT void cef_string_list_clear(cef_string_list_t list)
```

Комментарий исходника

```

Clear the string list.
```

<a id="sym-1778590"></a>

## cef_string_list_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_list.h, строка 78 · prototype

```
CEF_EXPORT void cef_string_list_free(cef_string_list_t list)
```

Комментарий исходника

```

Free the string list.
```

<a id="sym-1778591"></a>

## cef_string_list_copy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_list.h, строка 83 · prototype

```
CEF_EXPORT cef_string_list_t cef_string_list_copy(cef_string_list_t list)
```

Комментарий исходника

```

Creates a copy of an existing string list.
```

<a id="sym-1778592"></a>

## cef_string_map_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_map.h, строка 49 · prototype

```
CEF_EXPORT cef_string_map_t cef_string_map_alloc(void)
```

Комментарий исходника

```

Allocate a new string map.
```

<a id="sym-1778593"></a>

## cef_string_map_size

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_map.h, строка 54 · prototype

```
CEF_EXPORT size_t cef_string_map_size(cef_string_map_t map)
```

Комментарий исходника

```

Return the number of elements in the string map.
```

<a id="sym-1778594"></a>

## cef_string_map_find

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_map.h, строка 59 · prototype

```
CEF_EXPORT int cef_string_map_find(cef_string_map_t map,const cef_string_t * key,cef_string_t * value)
```

Комментарий исходника

```

Return the value assigned to the specified key.
```

<a id="sym-1778595"></a>

## cef_string_map_key

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_map.h, строка 66 · prototype

```
CEF_EXPORT int cef_string_map_key(cef_string_map_t map,size_t index,cef_string_t * key)
```

Комментарий исходника

```

Return the key at the specified zero-based string map index.
```

<a id="sym-1778596"></a>

## cef_string_map_value

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_map.h, строка 73 · prototype

```
CEF_EXPORT int cef_string_map_value(cef_string_map_t map,size_t index,cef_string_t * value)
```

Комментарий исходника

```

Return the value at the specified zero-based string map index.
```

<a id="sym-1778597"></a>

## cef_string_map_append

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_map.h, строка 81 · prototype

```
CEF_EXPORT int cef_string_map_append(cef_string_map_t map,const cef_string_t * key,const cef_string_t * value)
```

Комментарий исходника

```

Append a new key/value pair at the end of the string map. If the key exists,
overwrite the existing value with a new value w/o changing the pair order.
```

<a id="sym-1778598"></a>

## cef_string_map_clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_map.h, строка 88 · prototype

```
CEF_EXPORT void cef_string_map_clear(cef_string_map_t map)
```

Комментарий исходника

```

Clear the string map.
```

<a id="sym-1778599"></a>

## cef_string_map_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_map.h, строка 93 · prototype

```
CEF_EXPORT void cef_string_map_free(cef_string_map_t map)
```

Комментарий исходника

```

Free the string map.
```

<a id="sym-1778600"></a>

## cef_string_multimap_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_multimap.h, строка 50 · prototype

```
CEF_EXPORT cef_string_multimap_t cef_string_multimap_alloc(void)
```

Комментарий исходника

```

Allocate a new string multimap.
```

<a id="sym-1778601"></a>

## cef_string_multimap_size

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_multimap.h, строка 55 · prototype

```
CEF_EXPORT size_t cef_string_multimap_size(cef_string_multimap_t map)
```

Комментарий исходника

```

Return the number of elements in the string multimap.
```

<a id="sym-1778602"></a>

## cef_string_multimap_find_count

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_multimap.h, строка 60 · prototype

```
CEF_EXPORT size_t cef_string_multimap_find_count(cef_string_multimap_t map,const cef_string_t * key)
```

Комментарий исходника

```

Return the number of values with the specified key.
```

<a id="sym-1778603"></a>

## cef_string_multimap_enumerate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_multimap.h, строка 66 · prototype

```
CEF_EXPORT int cef_string_multimap_enumerate(cef_string_multimap_t map,const cef_string_t * key,size_t value_index,cef_string_t * value)
```

Комментарий исходника

```

Return the value_index-th value with the specified key.
```

<a id="sym-1778604"></a>

## cef_string_multimap_key

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_multimap.h, строка 74 · prototype

```
CEF_EXPORT int cef_string_multimap_key(cef_string_multimap_t map,size_t index,cef_string_t * key)
```

Комментарий исходника

```

Return the key at the specified zero-based string multimap index.
```

<a id="sym-1778605"></a>

## cef_string_multimap_value

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_multimap.h, строка 81 · prototype

```
CEF_EXPORT int cef_string_multimap_value(cef_string_multimap_t map,size_t index,cef_string_t * value)
```

Комментарий исходника

```

Return the value at the specified zero-based string multimap index.
```

<a id="sym-1778606"></a>

## cef_string_multimap_append

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_multimap.h, строка 88 · prototype

```
CEF_EXPORT int cef_string_multimap_append(cef_string_multimap_t map,const cef_string_t * key,const cef_string_t * value)
```

Комментарий исходника

```

Append a new key/value pair at the end of the string multimap.
```

<a id="sym-1778607"></a>

## cef_string_multimap_clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_multimap.h, строка 95 · prototype

```
CEF_EXPORT void cef_string_multimap_clear(cef_string_multimap_t map)
```

Комментарий исходника

```

Clear the string multimap.
```

<a id="sym-1778608"></a>

## cef_string_multimap_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_multimap.h, строка 100 · prototype

```
CEF_EXPORT void cef_string_multimap_free(cef_string_multimap_t map)
```

Комментарий исходника

```

Free the string multimap.
```

<a id="sym-1778609"></a>

## cef_string_wide_set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 95 · prototype

```
CEF_EXPORT int cef_string_wide_set(const wchar_t * src,size_t src_len,cef_string_wide_t * output,int copy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778610"></a>

## cef_string_utf8_set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 99 · prototype

```
CEF_EXPORT int cef_string_utf8_set(const char * src,size_t src_len,cef_string_utf8_t * output,int copy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778611"></a>

## cef_string_utf16_set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 103 · prototype

```
CEF_EXPORT int cef_string_utf16_set(const char16_t * src,size_t src_len,cef_string_utf16_t * output,int copy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778612"></a>

## cef_string_wide_clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 123 · prototype

```
CEF_EXPORT void cef_string_wide_clear(cef_string_wide_t * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778613"></a>

## cef_string_utf8_clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 124 · prototype

```
CEF_EXPORT void cef_string_utf8_clear(cef_string_utf8_t * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778614"></a>

## cef_string_utf16_clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 125 · prototype

```
CEF_EXPORT void cef_string_utf16_clear(cef_string_utf16_t * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778615"></a>

## cef_string_wide_cmp

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 131 · prototype

```
CEF_EXPORT int cef_string_wide_cmp(const cef_string_wide_t * str1,const cef_string_wide_t * str2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778616"></a>

## cef_string_utf8_cmp

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 133 · prototype

```
CEF_EXPORT int cef_string_utf8_cmp(const cef_string_utf8_t * str1,const cef_string_utf8_t * str2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778617"></a>

## cef_string_utf16_cmp

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 135 · prototype

```
CEF_EXPORT int cef_string_utf16_cmp(const cef_string_utf16_t * str1,const cef_string_utf16_t * str2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778618"></a>

## cef_string_wide_to_utf8

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 145 · prototype

```
CEF_EXPORT int cef_string_wide_to_utf8(const wchar_t * src,size_t src_len,cef_string_utf8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778619"></a>

## cef_string_utf8_to_wide

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 148 · prototype

```
CEF_EXPORT int cef_string_utf8_to_wide(const char * src,size_t src_len,cef_string_wide_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778620"></a>

## cef_string_wide_to_utf16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 152 · prototype

```
CEF_EXPORT int cef_string_wide_to_utf16(const wchar_t * src,size_t src_len,cef_string_utf16_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778621"></a>

## cef_string_utf16_to_wide

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 155 · prototype

```
CEF_EXPORT int cef_string_utf16_to_wide(const char16_t * src,size_t src_len,cef_string_wide_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778622"></a>

## cef_string_utf8_to_utf16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 159 · prototype

```
CEF_EXPORT int cef_string_utf8_to_utf16(const char * src,size_t src_len,cef_string_utf16_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778623"></a>

## cef_string_utf16_to_utf8

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 162 · prototype

```
CEF_EXPORT int cef_string_utf16_to_utf8(const char16_t * src,size_t src_len,cef_string_utf8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778624"></a>

## cef_string_ascii_to_wide

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 172 · prototype

```
CEF_EXPORT int cef_string_ascii_to_wide(const char * src,size_t src_len,cef_string_wide_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778625"></a>

## cef_string_ascii_to_utf16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 175 · prototype

```
CEF_EXPORT int cef_string_ascii_to_utf16(const char * src,size_t src_len,cef_string_utf16_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778626"></a>

## cef_string_userfree_wide_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 194 · prototype

```
CEF_EXPORT cef_string_userfree_wide_t cef_string_userfree_wide_alloc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778627"></a>

## cef_string_userfree_utf8_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 195 · prototype

```
CEF_EXPORT cef_string_userfree_utf8_t cef_string_userfree_utf8_alloc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778628"></a>

## cef_string_userfree_utf16_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 196 · prototype

```
CEF_EXPORT cef_string_userfree_utf16_t cef_string_userfree_utf16_alloc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778629"></a>

## cef_string_userfree_wide_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 203 · prototype

```
CEF_EXPORT void cef_string_userfree_wide_free(cef_string_userfree_wide_t str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778630"></a>

## cef_string_userfree_utf8_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 204 · prototype

```
CEF_EXPORT void cef_string_userfree_utf8_free(cef_string_userfree_utf8_t str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778631"></a>

## cef_string_userfree_utf16_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 205 · prototype

```
CEF_EXPORT void cef_string_userfree_utf16_free(cef_string_userfree_utf16_t str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778632"></a>

## cef_string_utf16_to_lower

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 212 · prototype

```
CEF_EXPORT int cef_string_utf16_to_lower(const char16_t * src,size_t src_len,cef_string_utf16_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778633"></a>

## cef_string_utf16_to_upper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_types.h, строка 215 · prototype

```
CEF_EXPORT int cef_string_utf16_to_upper(const char16_t * src,size_t src_len,cef_string_utf16_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778634"></a>

## CefStringTraitsWide::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 51 · function

```
void CefStringTraitsWide::clear(struct_type * s)
```

Передаёт управление cef_string_wide_clear с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает cef_string_wide_clear(s)
```

<a id="sym-1778635"></a>

## CefStringTraitsWide::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 52 · function

```
int CefStringTraitsWide::set(const char_type * src,size_t src_size,struct_type * output,int copy)
```

Возвращает результат cef_string_wide_set с аргументами src, src_size, output, copy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–57

```
56 Возвращает cef_string_wide_set(src, src_size, output, copy)
```

<a id="sym-1778636"></a>

## CefStringTraitsWide::compare

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 58 · function

```
int CefStringTraitsWide::compare(const struct_type * s1,const struct_type * s2)
```

Возвращает результат cef_string_wide_cmp с аргументами s1, s2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает cef_string_wide_cmp(s1, s2)
```

<a id="sym-1778637"></a>

## CefStringTraitsWide::userfree_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 61 · function

```
userfree_struct_type CefStringTraitsWide::userfree_alloc()
```

Возвращает результат cef_string_userfree_wide_alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–63

```
62 Возвращает cef_string_userfree_wide_alloc()
```

<a id="sym-1778638"></a>

## CefStringTraitsWide::userfree_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 64 · function

```
void CefStringTraitsWide::userfree_free(userfree_struct_type ufs)
```

Возвращает результат cef_string_userfree_wide_free с аргументами ufs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает cef_string_userfree_wide_free(ufs)
```

<a id="sym-1778639"></a>

## CefStringTraitsWide::from_ascii

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 69 · function

```
bool CefStringTraitsWide::from_ascii(const char * str,size_t len,struct_type * s)
```

AST · строки 69–71

```
70 Возвращает cef_string_ascii_to_wide(str, len, s) ? true : false
```

<a id="sym-1778640"></a>

## CefStringTraitsWide::to_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 72 · function

```
std::string CefStringTraitsWide::to_string(const struct_type * s)
```

AST · строки 72–82

```
73 Объявляет — cef_string_utf8_t cstr;
74 Вызывает memset(&cstr, 0, sizeof(cstr))
75 Вызывает cef_string_wide_to_utf8(s->str, s->length, &cstr)
76 Объявляет — std::string str;
77 Если (cstr.length > 0)
78   Записывает в str значение std::string(cstr.str, cstr.length)
80 Вызывает cef_string_utf8_clear(&cstr)
81 Возвращает str
```

<a id="sym-1778641"></a>

## CefStringTraitsWide::from_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 83 · function

```
bool CefStringTraitsWide::from_string(const std::string::value_type * data,size_t length,struct_type * s)
```

AST · строки 83–87

```
86 Возвращает cef_string_utf8_to_wide(data, length, s) ? true : false
```

<a id="sym-1778642"></a>

## CefStringTraitsWide::from_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 88 · function

```
bool CefStringTraitsWide::from_string(const std::string & str,struct_type * s)
```

AST · строки 88–90

```
89 Возвращает from_string(str.data(), str.length(), s)
```

<a id="sym-1778643"></a>

## CefStringTraitsWide::to_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 91 · function

```
std::wstring CefStringTraitsWide::to_wstring(const struct_type * s)
```

Возвращает результат std::wstring с аргументами s->str, s->length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает std::wstring(s->str, s->length)
```

<a id="sym-1778644"></a>

## CefStringTraitsWide::from_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 94 · function

```
bool CefStringTraitsWide::from_wstring(const std::wstring::value_type * data,size_t length,struct_type * s)
```

AST · строки 94–98

```
97 Возвращает cef_string_wide_set(data, length, s, true) ? true : false
```

<a id="sym-1778645"></a>

## CefStringTraitsWide::from_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 99 · function

```
bool CefStringTraitsWide::from_wstring(const std::wstring & str,struct_type * s)
```

AST · строки 99–101

```
100 Возвращает from_wstring(str.data(), str.length(), s)
```

<a id="sym-1778646"></a>

## CefStringTraitsWide::to_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 103 · function

```
std::u16string CefStringTraitsWide::to_string16(const struct_type * s)
```

AST · строки 103–114

```
104 Объявляет — cef_string_utf16_t cstr;
105 Вызывает memset(&cstr, 0, sizeof(cstr))
106 Вызывает cef_string_wide_to_utf16(s->str, s->length, &cstr)
107 Объявляет — std::u16string str;
108 Если (cstr.length > 0)
109   Записывает в str значение std::u16string( reinterpret_cast<std::u16string::value_type*>(cstr.str), cstr.length)
112 Вызывает cef_string_utf16_clear(&cstr)
113 Возвращает str
```

<a id="sym-1778647"></a>

## CefStringTraitsWide::from_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 115 · function

```
bool CefStringTraitsWide::from_string16(const std::u16string::value_type * data,size_t length,struct_type * s)
```

AST · строки 115–122

```
118 Возвращает cef_string_utf16_to_wide(reinterpret_cast<const char16_t*>(data), length, s) ? true : false
```

<a id="sym-1778648"></a>

## CefStringTraitsWide::to_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 124 · function

```
std::u16string CefStringTraitsWide::to_string16(const struct_type * s)
```

AST · строки 124–127

```
125 Возвращает std::u16string( reinterpret_cast<const std::u16string::value_type*>(s->str), s->length)
```

<a id="sym-1778649"></a>

## CefStringTraitsWide::from_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 128 · function

```
bool CefStringTraitsWide::from_string16(const std::u16string::value_type * data,size_t length,struct_type * s)
```

AST · строки 128–135

```
131 Возвращает cef_string_wide_set(reinterpret_cast<const wchar_t*>(data), length, s, true) ? true : false
```

<a id="sym-1778650"></a>

## CefStringTraitsWide::from_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 137 · function

```
bool CefStringTraitsWide::from_string16(const std::u16string & str,struct_type * s)
```

AST · строки 137–139

```
138 Возвращает from_string16(str.data(), str.length(), s)
```

<a id="sym-1778651"></a>

## CefStringTraitsUTF8::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 150 · function

```
void CefStringTraitsUTF8::clear(struct_type * s)
```

Передаёт управление cef_string_utf8_clear с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 150–150

```
150 Вызывает cef_string_utf8_clear(s)
```

<a id="sym-1778652"></a>

## CefStringTraitsUTF8::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 151 · function

```
int CefStringTraitsUTF8::set(const char_type * src,size_t src_size,struct_type * output,int copy)
```

Возвращает результат cef_string_utf8_set с аргументами src, src_size, output, copy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–156

```
155 Возвращает cef_string_utf8_set(src, src_size, output, copy)
```

<a id="sym-1778653"></a>

## CefStringTraitsUTF8::compare

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 157 · function

```
int CefStringTraitsUTF8::compare(const struct_type * s1,const struct_type * s2)
```

Возвращает результат cef_string_utf8_cmp с аргументами s1, s2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–159

```
158 Возвращает cef_string_utf8_cmp(s1, s2)
```

<a id="sym-1778654"></a>

## CefStringTraitsUTF8::userfree_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 160 · function

```
userfree_struct_type CefStringTraitsUTF8::userfree_alloc()
```

Возвращает результат cef_string_userfree_utf8_alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–162

```
161 Возвращает cef_string_userfree_utf8_alloc()
```

<a id="sym-1778655"></a>

## CefStringTraitsUTF8::userfree_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 163 · function

```
void CefStringTraitsUTF8::userfree_free(userfree_struct_type ufs)
```

Возвращает результат cef_string_userfree_utf8_free с аргументами ufs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–165

```
164 Возвращает cef_string_userfree_utf8_free(ufs)
```

<a id="sym-1778656"></a>

## CefStringTraitsUTF8::from_ascii

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 168 · function

```
bool CefStringTraitsUTF8::from_ascii(const char * str,size_t len,struct_type * s)
```

AST · строки 168–170

```
169 Возвращает cef_string_utf8_copy(str, len, s) ? true : false
```

<a id="sym-1778657"></a>

## CefStringTraitsUTF8::to_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 171 · function

```
std::string CefStringTraitsUTF8::to_string(const struct_type * s)
```

Возвращает результат std::string с аргументами s->str, s->length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–173

```
172 Возвращает std::string(s->str, s->length)
```

<a id="sym-1778658"></a>

## CefStringTraitsUTF8::from_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 174 · function

```
bool CefStringTraitsUTF8::from_string(const std::string::value_type * data,size_t length,struct_type * s)
```

AST · строки 174–178

```
177 Возвращает cef_string_utf8_copy(data, length, s) ? true : false
```

<a id="sym-1778659"></a>

## CefStringTraitsUTF8::from_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 179 · function

```
bool CefStringTraitsUTF8::from_string(const std::string & str,struct_type * s)
```

AST · строки 179–181

```
180 Возвращает from_string(str.c_str(), str.length(), s)
```

<a id="sym-1778660"></a>

## CefStringTraitsUTF8::to_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 182 · function

```
std::wstring CefStringTraitsUTF8::to_wstring(const struct_type * s)
```

AST · строки 182–192

```
183 Объявляет — cef_string_wide_t cstr;
184 Вызывает memset(&cstr, 0, sizeof(cstr))
185 Вызывает cef_string_utf8_to_wide(s->str, s->length, &cstr)
186 Объявляет — std::wstring str;
187 Если (cstr.length > 0)
188   Записывает в str значение std::wstring(cstr.str, cstr.length)
190 Вызывает cef_string_wide_clear(&cstr)
191 Возвращает str
```

<a id="sym-1778661"></a>

## CefStringTraitsUTF8::from_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 193 · function

```
bool CefStringTraitsUTF8::from_wstring(const std::wstring::value_type * data,size_t length,struct_type * s)
```

AST · строки 193–197

```
196 Возвращает cef_string_wide_to_utf8(data, length, s) ? true : false
```

<a id="sym-1778662"></a>

## CefStringTraitsUTF8::from_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 198 · function

```
bool CefStringTraitsUTF8::from_wstring(const std::wstring & str,struct_type * s)
```

AST · строки 198–200

```
199 Возвращает from_wstring(str.data(), str.length(), s)
```

<a id="sym-1778663"></a>

## CefStringTraitsUTF8::to_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 201 · function

```
std::u16string CefStringTraitsUTF8::to_string16(const struct_type * s)
```

AST · строки 201–212

```
202 Объявляет — cef_string_utf16_t cstr;
203 Вызывает memset(&cstr, 0, sizeof(cstr))
204 Вызывает cef_string_utf8_to_utf16(s->str, s->length, &cstr)
205 Объявляет — std::u16string str;
206 Если (cstr.length > 0)
207   Записывает в str значение std::u16string( reinterpret_cast<std::u16string::value_type*>(cstr.str), cstr.length)
210 Вызывает cef_string_utf16_clear(&cstr)
211 Возвращает str
```

<a id="sym-1778664"></a>

## CefStringTraitsUTF8::from_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 213 · function

```
bool CefStringTraitsUTF8::from_string16(const std::u16string::value_type * data,size_t length,struct_type * s)
```

AST · строки 213–220

```
216 Возвращает cef_string_utf16_to_utf8(reinterpret_cast<const char16_t*>(data), length, s) ? true : false
```

<a id="sym-1778665"></a>

## CefStringTraitsUTF8::from_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 221 · function

```
bool CefStringTraitsUTF8::from_string16(const std::u16string & str,struct_type * s)
```

AST · строки 221–223

```
222 Возвращает from_string16(str.data(), str.length(), s)
```

<a id="sym-1778666"></a>

## CefStringTraitsUTF16::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 234 · function

```
void CefStringTraitsUTF16::clear(struct_type * s)
```

Передаёт управление cef_string_utf16_clear с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 234–234

```
234 Вызывает cef_string_utf16_clear(s)
```

<a id="sym-1778667"></a>

## CefStringTraitsUTF16::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 235 · function

```
int CefStringTraitsUTF16::set(const char_type * src,size_t src_size,struct_type * output,int copy)
```

Возвращает результат cef_string_utf16_set с аргументами src, src_size, output, copy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–240

```
239 Возвращает cef_string_utf16_set(src, src_size, output, copy)
```

<a id="sym-1778668"></a>

## CefStringTraitsUTF16::compare

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 241 · function

```
int CefStringTraitsUTF16::compare(const struct_type * s1,const struct_type * s2)
```

Возвращает результат cef_string_utf16_cmp с аргументами s1, s2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–243

```
242 Возвращает cef_string_utf16_cmp(s1, s2)
```

<a id="sym-1778669"></a>

## CefStringTraitsUTF16::userfree_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 244 · function

```
userfree_struct_type CefStringTraitsUTF16::userfree_alloc()
```

Возвращает результат cef_string_userfree_utf16_alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–246

```
245 Возвращает cef_string_userfree_utf16_alloc()
```

<a id="sym-1778670"></a>

## CefStringTraitsUTF16::userfree_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 247 · function

```
void CefStringTraitsUTF16::userfree_free(userfree_struct_type ufs)
```

Возвращает результат cef_string_userfree_utf16_free с аргументами ufs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–249

```
248 Возвращает cef_string_userfree_utf16_free(ufs)
```

<a id="sym-1778671"></a>

## CefStringTraitsUTF16::from_ascii

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 252 · function

```
bool CefStringTraitsUTF16::from_ascii(const char * str,size_t len,struct_type * s)
```

AST · строки 252–254

```
253 Возвращает cef_string_ascii_to_utf16(str, len, s) ? true : false
```

<a id="sym-1778672"></a>

## CefStringTraitsUTF16::to_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 255 · function

```
std::string CefStringTraitsUTF16::to_string(const struct_type * s)
```

AST · строки 255–265

```
256 Объявляет — cef_string_utf8_t cstr;
257 Вызывает memset(&cstr, 0, sizeof(cstr))
258 Вызывает cef_string_utf16_to_utf8(s->str, s->length, &cstr)
259 Объявляет — std::string str;
260 Если (cstr.length > 0)
261   Записывает в str значение std::string(cstr.str, cstr.length)
263 Вызывает cef_string_utf8_clear(&cstr)
264 Возвращает str
```

<a id="sym-1778673"></a>

## CefStringTraitsUTF16::from_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 266 · function

```
bool CefStringTraitsUTF16::from_string(const std::string::value_type * data,size_t length,struct_type * s)
```

AST · строки 266–270

```
269 Возвращает cef_string_utf8_to_utf16(data, length, s) ? true : false
```

<a id="sym-1778674"></a>

## CefStringTraitsUTF16::from_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 271 · function

```
bool CefStringTraitsUTF16::from_string(const std::string & str,struct_type * s)
```

AST · строки 271–273

```
272 Возвращает from_string(str.data(), str.length(), s)
```

<a id="sym-1778675"></a>

## CefStringTraitsUTF16::to_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 275 · function

```
std::wstring CefStringTraitsUTF16::to_wstring(const struct_type * s)
```

AST · строки 275–285

```
276 Объявляет — cef_string_wide_t cstr;
277 Вызывает memset(&cstr, 0, sizeof(cstr))
278 Вызывает cef_string_utf16_to_wide(s->str, s->length, &cstr)
279 Объявляет — std::wstring str;
280 Если (cstr.length > 0)
281   Записывает в str значение std::wstring(cstr.str, cstr.length)
283 Вызывает cef_string_wide_clear(&cstr)
284 Возвращает str
```

<a id="sym-1778676"></a>

## CefStringTraitsUTF16::from_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 286 · function

```
bool CefStringTraitsUTF16::from_wstring(const std::wstring::value_type * data,size_t length,struct_type * s)
```

AST · строки 286–290

```
289 Возвращает cef_string_wide_to_utf16(data, length, s) ? true : false
```

<a id="sym-1778677"></a>

## CefStringTraitsUTF16::to_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 292 · function

```
std::wstring CefStringTraitsUTF16::to_wstring(const struct_type * s)
```

AST · строки 292–294

```
293 Возвращает std::wstring(reinterpret_cast<wchar_t*>(s->str), s->length)
```

<a id="sym-1778678"></a>

## CefStringTraitsUTF16::from_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 295 · function

```
bool CefStringTraitsUTF16::from_wstring(const std::wstring::value_type * data,size_t length,struct_type * s)
```

AST · строки 295–302

```
298 Возвращает cef_string_utf16_set(reinterpret_cast<const char16_t*>(data), length, s, true) ? true : false
```

<a id="sym-1778679"></a>

## CefStringTraitsUTF16::from_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 304 · function

```
bool CefStringTraitsUTF16::from_wstring(const std::wstring & str,struct_type * s)
```

AST · строки 304–306

```
305 Возвращает from_wstring(str.data(), str.length(), s)
```

<a id="sym-1778680"></a>

## CefStringTraitsUTF16::to_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 307 · function

```
std::u16string CefStringTraitsUTF16::to_string16(const struct_type * s)
```

AST · строки 307–310

```
308 Возвращает std::u16string( reinterpret_cast<const std::u16string::value_type*>(s->str), s->length)
```

<a id="sym-1778681"></a>

## CefStringTraitsUTF16::from_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 311 · function

```
bool CefStringTraitsUTF16::from_string16(const std::u16string::value_type * data,size_t length,struct_type * s)
```

AST · строки 311–318

```
314 Возвращает cef_string_utf16_set(reinterpret_cast<const char16_t*>(data), length, s, true) ? true : false
```

<a id="sym-1778682"></a>

## CefStringTraitsUTF16::from_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 319 · function

```
bool CefStringTraitsUTF16::from_string16(const std::u16string & str,struct_type * s)
```

AST · строки 319–321

```
320 Возвращает from_string16(str.data(), str.length(), s)
```

<a id="sym-1778683"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 365 · function

```
CefStringBase::CefStringBase()
```

AST · строки 365–365

```
365 Инициализирует — : string_(NULL), owner_(false)
365 Пустое тело функции.
```

<a id="sym-1778684"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 370 · function

```
CefStringBase::CefStringBase(const CefStringBase & str)
```

AST · строки 370–372

```
370 Инициализирует — : string_(NULL), owner_(false)
371 Вызывает FromString(str.c_str(), str.length(), true)
```

<a id="sym-1778685"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 379 · function

```
CefStringBase::CefStringBase(const std::string & src)
```

AST · строки 379–381

```
379 Инициализирует — : string_(NULL), owner_(false)
380 Вызывает FromString(src)
```

<a id="sym-1778686"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 382 · function

```
CefStringBase::CefStringBase(const char * src,size_t length=0)
```

AST · строки 382–387

```
383 Инициализирует — : string_(NULL), owner_(false)
384 Если (src)
385   Вызывает FromString(src, length)
```

<a id="sym-1778687"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 394 · function

```
CefStringBase::CefStringBase(const std::wstring & src)
```

AST · строки 394–396

```
394 Инициализирует — : string_(NULL), owner_(false)
395 Вызывает FromWString(src)
```

<a id="sym-1778688"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 397 · function

```
CefStringBase::CefStringBase(const wchar_t * src,size_t length=0)
```

AST · строки 397–402

```
398 Инициализирует — : string_(NULL), owner_(false)
399 Если (src)
400   Вызывает FromWString(src, length)
```

<a id="sym-1778689"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 409 · function

```
CefStringBase::CefStringBase(const std::u16string & src)
```

AST · строки 409–411

```
409 Инициализирует — : string_(NULL), owner_(false)
410 Вызывает FromString16(src)
```

<a id="sym-1778690"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 412 · function

```
CefStringBase::CefStringBase(const std::u16string::value_type * src,size_t length=0)
```

AST · строки 412–417

```
413 Инициализирует — : string_(NULL), owner_(false)
414 Если (src)
415   Вызывает FromString16(src, length)
```

<a id="sym-1778691"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 425 · function

```
CefStringBase::CefStringBase(const char_type * src,size_t src_len,bool copy)
```

AST · строки 425–430

```
426 Инициализирует — : string_(NULL), owner_(false)
427 Если (src && src_len > 0)
428   Вызывает FromString(src, src_len, copy)
```

<a id="sym-1778692"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 437 · function

```
CefStringBase::CefStringBase(const struct_type * src)
```

AST · строки 437–443

```
437 Инициализирует — : string_(NULL), owner_(false)
438 Если (!src)
439   Завершает вызов без значения
442 Вызывает Attach(const_cast<struct_type*>(src), false)
```

<a id="sym-1778693"></a>

## CefStringBase::~CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 445 · function

```
CefStringBase::~CefStringBase()
```

Передаёт управление ClearAndFree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 445–445

```
445 Вызывает ClearAndFree()
```

<a id="sym-1778694"></a>

## CefStringBase::c_str

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 453 · function

```
const char_type * CefStringBase::c_str() const
```

AST · строки 453–453

```
453 Возвращает (string_ ? string_->str : NULL)
```

<a id="sym-1778695"></a>

## CefStringBase::length

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 458 · function

```
size_t CefStringBase::length() const
```

AST · строки 458–458

```
458 Возвращает (string_ ? string_->length : 0)
```

<a id="sym-1778696"></a>

## CefStringBase::size

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 463 · function

```
size_t CefStringBase::size() const
```

Возвращает результат length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–463

```
463 Возвращает length()
```

<a id="sym-1778697"></a>

## CefStringBase::empty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 468 · function

```
bool CefStringBase::empty() const
```

AST · строки 468–468

```
468 Возвращает (string_ == NULL || string_->length == 0)
```

<a id="sym-1778698"></a>

## CefStringBase::compare

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 473 · function

```
int CefStringBase::compare(const CefStringBase & str) const
```

AST · строки 473–484

```
474 Если (empty() && str.empty())
475   Возвращает 0
477 Если (empty())
478   Возвращает -1
480 Если (str.empty())
481   Возвращает 1
483 Возвращает traits::compare(string_, str.GetStruct())
```

<a id="sym-1778699"></a>

## CefStringBase::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 489 · function

```
void CefStringBase::clear()
```

AST · строки 489–493

```
490 Если (string_)
491   Вызывает traits::clear(string_)
```

<a id="sym-1778700"></a>

## CefStringBase::swap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 498 · function

```
void CefStringBase::swap(CefStringBase & str)
```

AST · строки 498–505

```
499 Объявляет — struct_type* tmp_string = string_;
500 Объявляет — bool tmp_owner = owner_;
501 Записывает в string_ значение str.string_
502 Записывает в owner_ значение str.owner_
503 Записывает в str.string_ значение tmp_string
504 Записывает в str.owner_ значение tmp_owner
```

<a id="sym-1778701"></a>

## CefStringBase::IsOwner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 512 · function

```
bool CefStringBase::IsOwner() const
```

AST · строки 512–512

```
512 Возвращает owner_
```

<a id="sym-1778702"></a>

## CefStringBase::GetStruct

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 518 · function

```
const struct_type * CefStringBase::GetStruct() const
```

AST · строки 518–518

```
518 Возвращает string_
```

<a id="sym-1778703"></a>

## CefStringBase::GetWritableStruct

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 524 · function

```
struct_type * CefStringBase::GetWritableStruct()
```

AST · строки 524–527

```
525 Вызывает AllocIfNeeded()
526 Возвращает string_
```

<a id="sym-1778704"></a>

## CefStringBase::ClearAndFree

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 533 · function

```
void CefStringBase::ClearAndFree()
```

AST · строки 533–543

```
534 Если (!string_)
535   Завершает вызов без значения
537 Если (owner_)
538   Вызывает clear()
539   Операция — delete string_
541 Записывает в string_ значение NULL
542 Записывает в owner_ значение false
```

<a id="sym-1778705"></a>

## CefStringBase::Attach

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 549 · function

```
void CefStringBase::Attach(struct_type * str,bool owner)
```

AST · строки 549–555

```
551 Вызывает ClearAndFree()
553 Записывает в string_ значение str
554 Записывает в owner_ значение owner
```

<a id="sym-1778706"></a>

## CefStringBase::AttachToUserFree

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 562 · function

```
void CefStringBase::AttachToUserFree(userfree_struct_type str)
```

AST · строки 562–577

```
564 Вызывает ClearAndFree()
566 Если (!str)
567   Завершает вызов без значения
570 Вызывает AllocIfNeeded()
571 Записывает в owner_ значение true
572 Вызывает memcpy(string_, str, sizeof(struct_type))
575 Вызывает memset(str, 0, sizeof(struct_type))
576 Вызывает traits::userfree_free(str)
```

<a id="sym-1778707"></a>

## CefStringBase::Detach

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 584 · function

```
void CefStringBase::Detach()
```

AST · строки 584–587

```
585 Записывает в string_ значение NULL
586 Записывает в owner_ значение false
```

<a id="sym-1778708"></a>

## CefStringBase::DetachToUserFree

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 594 · function

```
userfree_struct_type CefStringBase::DetachToUserFree()
```

AST · строки 594–613

```
595 Если (empty())
596   Возвращает NULL
599 Объявляет — userfree_struct_type str = traits::userfree_alloc();
600 Если (owner_)
602   Вызывает memcpy(str, string_, sizeof(struct_type))
604   Вызывает memset(string_, 0, sizeof(struct_type))
605 Иначе
607   Вызывает traits::set(string_->str, string_->length, str, /*copy=*/true)
610 Вызывает ClearAndFree()
612 Возвращает str
```

<a id="sym-1778709"></a>

## CefStringBase::FromString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 621 · function

```
bool CefStringBase::FromString(const char_type * src,size_t src_len,bool copy)
```

AST · строки 621–628

```
622 Если (src == NULL || src_len == 0)
623   Вызывает clear()
624   Возвращает true
626 Вызывает AllocIfNeeded()
627 Возвращает traits::set(src, src_len, string_, copy) ? true : false
```

<a id="sym-1778710"></a>

## CefStringBase::FromASCII

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 635 · function

```
bool CefStringBase::FromASCII(const char * str)
```

AST · строки 635–643

```
636 Объявляет — size_t len = str ? strlen(str) : 0;
637 Если (len == 0)
638   Вызывает clear()
639   Возвращает true
641 Вызывает AllocIfNeeded()
642 Возвращает traits::from_ascii(str, len, string_)
```

<a id="sym-1778711"></a>

## CefStringBase::ToString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 649 · function

```
std::string CefStringBase::ToString() const
```

AST · строки 649–654

```
650 Если (empty())
651   Возвращает std::string()
653 Возвращает traits::to_string(string_)
```

<a id="sym-1778712"></a>

## CefStringBase::FromString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 661 · function

```
bool CefStringBase::FromString(const std::string & str)
```

AST · строки 661–668

```
662 Если (str.empty())
663   Вызывает clear()
664   Возвращает true
666 Вызывает AllocIfNeeded()
667 Возвращает traits::from_string(str, string_)
```

<a id="sym-1778713"></a>

## CefStringBase::FromString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 675 · function

```
bool CefStringBase::FromString(const std::string::value_type * data,size_t length=0)
```

AST · строки 675–685

```
676 Если (data && length == 0)
677   Записывает в length значение std::char_traits<std::string::value_type>::length(data)
679 Если (!data || length == 0)
680   Вызывает clear()
681   Возвращает true
683 Вызывает AllocIfNeeded()
684 Возвращает traits::from_string(data, length, string_)
```

<a id="sym-1778714"></a>

## CefStringBase::ToWString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 691 · function

```
std::wstring CefStringBase::ToWString() const
```

AST · строки 691–696

```
692 Если (empty())
693   Возвращает std::wstring()
695 Возвращает traits::to_wstring(string_)
```

<a id="sym-1778715"></a>

## CefStringBase::FromWString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 703 · function

```
bool CefStringBase::FromWString(const std::wstring & str)
```

AST · строки 703–710

```
704 Если (str.empty())
705   Вызывает clear()
706   Возвращает true
708 Вызывает AllocIfNeeded()
709 Возвращает traits::from_wstring(str, string_)
```

<a id="sym-1778716"></a>

## CefStringBase::FromWString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 717 · function

```
bool CefStringBase::FromWString(const std::wstring::value_type * data,size_t length=0)
```

AST · строки 717–727

```
718 Если (data && length == 0)
719   Записывает в length значение std::char_traits<std::wstring::value_type>::length(data)
721 Если (!data || length == 0)
722   Вызывает clear()
723   Возвращает true
725 Вызывает AllocIfNeeded()
726 Возвращает traits::from_wstring(data, length, string_)
```

<a id="sym-1778717"></a>

## CefStringBase::ToString16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 733 · function

```
std::u16string CefStringBase::ToString16() const
```

AST · строки 733–738

```
734 Если (empty())
735   Возвращает std::u16string()
737 Возвращает traits::to_string16(string_)
```

<a id="sym-1778718"></a>

## CefStringBase::FromString16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 745 · function

```
bool CefStringBase::FromString16(const std::u16string & str)
```

AST · строки 745–752

```
746 Если (str.empty())
747   Вызывает clear()
748   Возвращает true
750 Вызывает AllocIfNeeded()
751 Возвращает traits::from_string16(str, string_)
```

<a id="sym-1778719"></a>

## CefStringBase::FromString16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 759 · function

```
bool CefStringBase::FromString16(const std::u16string::value_type * data,size_t length=0)
```

AST · строки 759–769

```
760 Если (data && length == 0)
761   Записывает в length значение std::char_traits<std::u16string::value_type>::length(data)
763 Если (!data || length == 0)
764   Вызывает clear()
765   Возвращает true
767 Вызывает AllocIfNeeded()
768 Возвращает traits::from_string16(data, length, string_)
```

<a id="sym-1778720"></a>

## CefStringBase::operator <

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 774 · function

```
bool CefStringBase::operator <(const CefStringBase & str) const
```

AST · строки 774–774

```
774 Возвращает (compare(str) < 0)
```

<a id="sym-1778721"></a>

## CefStringBase::operator <=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 775 · function

```
bool CefStringBase::operator <=(const CefStringBase & str) const
```

AST · строки 775–777

```
776 Возвращает (compare(str) <= 0)
```

<a id="sym-1778722"></a>

## CefStringBase::operator >

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 778 · function

```
bool CefStringBase::operator >(const CefStringBase & str) const
```

AST · строки 778–778

```
778 Возвращает (compare(str) > 0)
```

<a id="sym-1778723"></a>

## CefStringBase::operator >=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 779 · function

```
bool CefStringBase::operator >=(const CefStringBase & str) const
```

AST · строки 779–781

```
780 Возвращает (compare(str) >= 0)
```

<a id="sym-1778724"></a>

## CefStringBase::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 782 · function

```
bool CefStringBase::operator ==(const CefStringBase & str) const
```

AST · строки 782–784

```
783 Возвращает (compare(str) == 0)
```

<a id="sym-1778725"></a>

## CefStringBase::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 785 · function

```
bool CefStringBase::operator !=(const CefStringBase & str) const
```

AST · строки 785–787

```
786 Возвращает (compare(str) != 0)
```

<a id="sym-1778726"></a>

## CefStringBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 792 · function

```
CefStringBase & CefStringBase::operator =(const CefStringBase & str)
```

Границы Ctags · строки 792–795

```
793 Вызывает FromString(str.c_str(), str.length(), true)
794 Возвращает *this
```

<a id="sym-1778727"></a>

## CefStringBase::operator std::string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 796 · function

```
CefStringBase::operator std::string() const
```

Возвращает результат ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 796–796

```
796 Возвращает ToString()
```

<a id="sym-1778728"></a>

## CefStringBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 797 · function

```
CefStringBase & CefStringBase::operator =(const std::string & str)
```

Границы Ctags · строки 797–800

```
798 Вызывает FromString(str)
799 Возвращает *this
```

<a id="sym-1778729"></a>

## CefStringBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 801 · function

```
CefStringBase & CefStringBase::operator =(const std::string::value_type * str)
```

Границы Ctags · строки 801–804

```
802 Вызывает FromString(str)
803 Возвращает *this
```

<a id="sym-1778730"></a>

## CefStringBase::operator std::wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 805 · function

```
CefStringBase::operator std::wstring() const
```

Возвращает результат ToWString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 805–805

```
805 Возвращает ToWString()
```

<a id="sym-1778731"></a>

## CefStringBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 806 · function

```
CefStringBase & CefStringBase::operator =(const std::wstring & str)
```

Границы Ctags · строки 806–809

```
807 Вызывает FromWString(str)
808 Возвращает *this
```

<a id="sym-1778732"></a>

## CefStringBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 810 · function

```
CefStringBase & CefStringBase::operator =(const std::wstring::value_type * str)
```

Границы Ctags · строки 810–813

```
811 Вызывает FromWString(str)
812 Возвращает *this
```

<a id="sym-1778733"></a>

## CefStringBase::operator std::u16string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 814 · function

```
CefStringBase::operator std::u16string() const
```

Возвращает результат ToString16 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 814–814

```
814 Возвращает ToString16()
```

<a id="sym-1778734"></a>

## CefStringBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 815 · function

```
CefStringBase & CefStringBase::operator =(const std::u16string & str)
```

Границы Ctags · строки 815–818

```
816 Вызывает FromString16(str)
817 Возвращает *this
```

<a id="sym-1778735"></a>

## CefStringBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 819 · function

```
CefStringBase & CefStringBase::operator =(const std::u16string::value_type * str)
```

Границы Ctags · строки 819–822

```
820 Вызывает FromString16(str)
821 Возвращает *this
```

<a id="sym-1778736"></a>

## CefStringBase::operator base::FilePath

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 826 · function

```
CefStringBase::operator base::FilePath() const
```

Границы Ctags · строки 826–832

```
827 Ветка препроцессора — #if defined(OS_WIN)
828   Возвращает base::FilePath(ToWString())
829   Ветка препроцессора — #else
830     Возвращает base::FilePath(ToString())
```

<a id="sym-1778737"></a>

## CefStringBase::AllocIfNeeded

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_string_wrappers.h, строка 837 · function

```
void CefStringBase::AllocIfNeeded()
```

AST · строки 837–843

```
838 Если (string_ == NULL)
839   Записывает в string_ значение new struct_type
840   Вызывает memset(string_, 0, sizeof(struct_type))
841   Записывает в owner_ значение true
```

<a id="sym-1778738"></a>

## cef_get_current_platform_thread_id

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_thread_internal.h, строка 58 · prototype

```
CEF_EXPORT cef_platform_thread_id_t cef_get_current_platform_thread_id(void)
```

Комментарий исходника

```

Returns the current platform thread ID.
```

<a id="sym-1778739"></a>

## cef_get_current_platform_thread_handle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_thread_internal.h, строка 72 · prototype

```
CEF_EXPORT cef_platform_thread_handle_t cef_get_current_platform_thread_handle(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778740"></a>

## cef_time_to_timet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time.h, строка 105 · prototype

```
CEF_EXPORT int cef_time_to_timet(const cef_time_t * cef_time,time_t * time)
```

Комментарий исходника

```

Converts cef_time_t to/from time_t. Returns true (1) on success and false
(0) on failure.
```

<a id="sym-1778741"></a>

## cef_time_from_timet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time.h, строка 106 · prototype

```
CEF_EXPORT int cef_time_from_timet(time_t time,cef_time_t * cef_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778742"></a>

## cef_time_to_doublet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time.h, строка 114 · prototype

```
CEF_EXPORT int cef_time_to_doublet(const cef_time_t * cef_time,double * time)
```

Комментарий исходника

```

Converts cef_time_t to/from a double which is the number of seconds since
epoch (Jan 1, 1970). Webkit uses this format to represent time. A value of 0
means "not initialized". Returns true (1) on success and false (0) on
failure.
```

<a id="sym-1778743"></a>

## cef_time_from_doublet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time.h, строка 115 · prototype

```
CEF_EXPORT int cef_time_from_doublet(double time,cef_time_t * cef_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778744"></a>

## cef_time_now

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time.h, строка 121 · prototype

```
CEF_EXPORT int cef_time_now(cef_time_t * cef_time)
```

Комментарий исходника

```

Retrieve the current system time. Returns true (1) on success and false (0)
on failure.
```

<a id="sym-1778745"></a>

## cef_basetime_now

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time.h, строка 126 · prototype

```
CEF_EXPORT cef_basetime_t cef_basetime_now(void)
```

Комментарий исходника

```

Retrieve the current system time.
```

<a id="sym-1778746"></a>

## cef_time_delta

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time.h, строка 132 · prototype

```
CEF_EXPORT int cef_time_delta(const cef_time_t * cef_time1,const cef_time_t * cef_time2,long long * delta)
```

Комментарий исходника

```

Retrieve the delta in milliseconds between two time values. Returns true (1)
on success and false (0) on failure.
```

<a id="sym-1778747"></a>

## cef_time_to_basetime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time.h, строка 140 · prototype

```
CEF_EXPORT int cef_time_to_basetime(const cef_time_t * from,cef_basetime_t * to)
```

Комментарий исходника

```

Converts cef_time_t to cef_basetime_t. Returns true (1) on success and
false (0) on failure.
```

<a id="sym-1778748"></a>

## cef_time_from_basetime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time.h, строка 146 · prototype

```
CEF_EXPORT int cef_time_from_basetime(const cef_basetime_t from,cef_time_t * to)
```

Комментарий исходника

```

Converts cef_basetime_t to cef_time_t. Returns true (1) on success and
false (0) on failure.
```

<a id="sym-1778749"></a>

## CefBaseTime::CefBaseTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time_wrappers.h, строка 49 · function

```
CefBaseTime::CefBaseTime()
```

AST · строки 49–49

```
49 Инициализирует — : cef_basetime_t{}
49 Пустое тело функции.
```

<a id="sym-1778750"></a>

## CefBaseTime::CefBaseTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time_wrappers.h, строка 50 · function

```
CefBaseTime::CefBaseTime(const cef_basetime_t & value)
```

AST · строки 50–50

```
50 Инициализирует — : cef_basetime_t(value)
50 Пустое тело функции.
```

<a id="sym-1778751"></a>

## CefBaseTime::CefBaseTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time_wrappers.h, строка 53 · function

```
CefBaseTime::CefBaseTime(const base::Time & value)
```

AST · строки 53–54

```
54 Инициализирует — : cef_basetime_t{value.ToDeltaSinceWindowsEpoch().InMicroseconds()}
54 Пустое тело функции.
```

<a id="sym-1778752"></a>

## CefBaseTime::operator base::Time

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time_wrappers.h, строка 56 · function

```
CefBaseTime::operator base::Time() const
```

Границы Ctags · строки 56–58

```
57 Возвращает base::Time::FromDeltaSinceWindowsEpoch(base::Microseconds(val))
```

<a id="sym-1778753"></a>

## CefBaseTime::Now

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time_wrappers.h, строка 61 · function

```
CefBaseTime CefBaseTime::Now()
```

Возвращает результат cef_basetime_now без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает cef_basetime_now()
```

<a id="sym-1778754"></a>

## CefTime::CefTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time_wrappers.h, строка 69 · function

```
CefTime::CefTime()
```

AST · строки 69–69

```
69 Инициализирует — : cef_time_t{}
69 Пустое тело функции.
```

<a id="sym-1778755"></a>

## CefTime::CefTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time_wrappers.h, строка 70 · function

```
CefTime::CefTime(const cef_time_t & r)
```

AST · строки 70–70

```
70 Инициализирует — : cef_time_t(r)
70 Пустое тело функции.
```

<a id="sym-1778756"></a>

## CefTime::CefTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time_wrappers.h, строка 71 · function

```
CefTime::CefTime(time_t r)
```

Передаёт управление SetTimeT с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает SetTimeT(r)
```

<a id="sym-1778757"></a>

## CefTime::CefTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time_wrappers.h, строка 72 · function

```
CefTime::CefTime(double r)
```

Передаёт управление SetDoubleT с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 72–72

```
72 Вызывает SetDoubleT(r)
```

<a id="sym-1778758"></a>

## CefTime::SetTimeT

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time_wrappers.h, строка 77 · function

```
void CefTime::SetTimeT(time_t r)
```

Передаёт управление cef_time_from_timet с аргументами r, this. Сам вызов записан как отдельная инструкция.

AST · строки 77–77

```
77 Вызывает cef_time_from_timet(r, this)
```

<a id="sym-1778759"></a>

## CefTime::GetTimeT

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time_wrappers.h, строка 78 · function

```
time_t CefTime::GetTimeT() const
```

AST · строки 78–82

```
79 Объявляет — time_t time = 0;
80 Вызывает cef_time_to_timet(this, &time)
81 Возвращает time
```

<a id="sym-1778760"></a>

## CefTime::SetDoubleT

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time_wrappers.h, строка 89 · function

```
void CefTime::SetDoubleT(double r)
```

Передаёт управление cef_time_from_doublet с аргументами r, this. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает cef_time_from_doublet(r, this)
```

<a id="sym-1778761"></a>

## CefTime::GetDoubleT

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time_wrappers.h, строка 90 · function

```
double CefTime::GetDoubleT() const
```

AST · строки 90–94

```
91 Объявляет — double time = 0;
92 Вызывает cef_time_to_doublet(this, &time)
93 Возвращает time
```

<a id="sym-1778762"></a>

## CefTime::Now

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time_wrappers.h, строка 99 · function

```
void CefTime::Now()
```

Передаёт управление cef_time_now с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 99–99

```
99 Вызывает cef_time_now(this)
```

<a id="sym-1778763"></a>

## CefTime::Delta

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_time_wrappers.h, строка 104 · function

```
long long CefTime::Delta(const CefTime & other)
```

AST · строки 104–108

```
105 Объявляет — long long delta = 0;
106 Вызывает cef_time_delta(this, &other, &delta)
107 Возвращает delta
```

<a id="sym-1778764"></a>

## cef_trace_event_instant

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_trace_event_internal.h, строка 51 · prototype

```
CEF_EXPORT void cef_trace_event_instant(const char * category,const char * name,const char * arg1_name,uint64_t arg1_val,const char * arg2_name,uint64_t arg2_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778765"></a>

## cef_trace_event_begin

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_trace_event_internal.h, строка 57 · prototype

```
CEF_EXPORT void cef_trace_event_begin(const char * category,const char * name,const char * arg1_name,uint64_t arg1_val,const char * arg2_name,uint64_t arg2_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778766"></a>

## cef_trace_event_end

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_trace_event_internal.h, строка 63 · prototype

```
CEF_EXPORT void cef_trace_event_end(const char * category,const char * name,const char * arg1_name,uint64_t arg1_val,const char * arg2_name,uint64_t arg2_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778767"></a>

## cef_trace_counter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_trace_event_internal.h, строка 69 · prototype

```
CEF_EXPORT void cef_trace_counter(const char * category,const char * name,const char * value1_name,uint64_t value1_val,const char * value2_name,uint64_t value2_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778768"></a>

## cef_trace_counter_id

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_trace_event_internal.h, строка 75 · prototype

```
CEF_EXPORT void cef_trace_counter_id(const char * category,const char * name,uint64_t id,const char * value1_name,uint64_t value1_val,const char * value2_name,uint64_t value2_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778769"></a>

## cef_trace_event_async_begin

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_trace_event_internal.h, строка 82 · prototype

```
CEF_EXPORT void cef_trace_event_async_begin(const char * category,const char * name,uint64_t id,const char * arg1_name,uint64_t arg1_val,const char * arg2_name,uint64_t arg2_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778770"></a>

## cef_trace_event_async_step_into

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_trace_event_internal.h, строка 89 · prototype

```
CEF_EXPORT void cef_trace_event_async_step_into(const char * category,const char * name,uint64_t id,uint64_t step,const char * arg1_name,uint64_t arg1_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778771"></a>

## cef_trace_event_async_step_past

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_trace_event_internal.h, строка 95 · prototype

```
CEF_EXPORT void cef_trace_event_async_step_past(const char * category,const char * name,uint64_t id,uint64_t step,const char * arg1_name,uint64_t arg1_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778772"></a>

## cef_trace_event_async_end

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_trace_event_internal.h, строка 101 · prototype

```
CEF_EXPORT void cef_trace_event_async_end(const char * category,const char * name,uint64_t id,const char * arg1_name,uint64_t arg1_val,const char * arg2_name,uint64_t arg2_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778773"></a>

## CefStructBase::CefStructBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 50 · function

```
CefStructBase::CefStructBase()
```

AST · строки 50–50

```
50 Инициализирует — : attached_to_(NULL)
50 Вызывает Init()
```

<a id="sym-1778774"></a>

## CefStructBase::~CefStructBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 51 · function

```
CefStructBase::~CefStructBase()
```

AST · строки 51–57

```
54 Если (!attached_to_)
55   Вызывает Clear(this)
```

<a id="sym-1778775"></a>

## CefStructBase::CefStructBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 59 · function

```
CefStructBase::CefStructBase(const CefStructBase & r)
```

AST · строки 59–62

```
60 Вызывает Init()
61 Записывает в *this значение r
```

<a id="sym-1778776"></a>

## CefStructBase::CefStructBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 63 · function

```
CefStructBase::CefStructBase(const struct_type & r)
```

AST · строки 63–66

```
64 Вызывает Init()
65 Записывает в *this значение r
```

<a id="sym-1778777"></a>

## CefStructBase::AttachTo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 72 · function

```
void CefStructBase::AttachTo(struct_type & source)
```

AST · строки 72–84

```
75 Если (!attached_to_)
76   Вызывает Clear(this)
80 Записывает в attached_to_ значение &source
83 Вызывает memcpy(static_cast<struct_type*>(this), &source, sizeof(struct_type))
```

<a id="sym-1778778"></a>

## CefStructBase::DetachTo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 89 · function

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

<a id="sym-1778779"></a>

## CefStructBase::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 107 · function

```
void CefStructBase::Set(const struct_type & source,bool copy)
```

Передаёт управление traits::set с аргументами &source, this, copy. Сам вызов записан как отдельная инструкция.

AST · строки 107–109

```
108 Вызывает traits::set(&source, this, copy)
```

<a id="sym-1778780"></a>

## CefStructBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 111 · function

```
CefStructBase & CefStructBase::operator =(const CefStructBase & s)
```

Границы Ctags · строки 111–113

```
112 Возвращает operator=(static_cast<const struct_type&>(s))
```

<a id="sym-1778781"></a>

## CefStructBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 115 · function

```
CefStructBase & CefStructBase::operator =(const struct_type & s)
```

Границы Ctags · строки 115–118

```
116 Вызывает Set(s, true)
117 Возвращает *this
```

<a id="sym-1778782"></a>

## CefStructBase::Init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 121 · function

```
void CefStructBase::Init()
```

AST · строки 121–125

```
122 Вызывает memset(static_cast<struct_type*>(this), 0, sizeof(struct_type))
123 Записывает в attached_to_ значение NULL
124 Вызывает traits::init(this)
```

<a id="sym-1778783"></a>

## CefStructBase::Clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 127 · function

```
void CefStructBase::Clear(struct_type * s)
```

Передаёт управление traits::clear с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 127–127

```
127 Вызывает traits::clear(s)
```

<a id="sym-1778784"></a>

## CefPoint::CefPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 137 · function

```
CefPoint::CefPoint()
```

AST · строки 137–137

```
137 Инициализирует — : cef_point_t{}
137 Пустое тело функции.
```

<a id="sym-1778785"></a>

## CefPoint::CefPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 138 · function

```
CefPoint::CefPoint(const cef_point_t & r)
```

AST · строки 138–138

```
138 Инициализирует — : cef_point_t(r)
138 Пустое тело функции.
```

<a id="sym-1778786"></a>

## CefPoint::CefPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 139 · function

```
CefPoint::CefPoint(int x,int y)
```

AST · строки 139–139

```
139 Инициализирует — : cef_point_t{x, y}
139 Пустое тело функции.
```

<a id="sym-1778787"></a>

## CefPoint::IsEmpty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 141 · function

```
bool CefPoint::IsEmpty() const
```

AST · строки 141–141

```
141 Возвращает x <= 0 && y <= 0
```

<a id="sym-1778788"></a>

## CefPoint::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 142 · function

```
void CefPoint::Set(int x_val,int y_val)
```

AST · строки 142–142

```
142 Операция — x = x_val, y = y_val
```

<a id="sym-1778789"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 145 · function

```
bool operator ==(const CefPoint & a,const CefPoint & b)
```

AST · строки 145–147

```
146 Возвращает a.x == b.x && a.y == b.y
```

<a id="sym-1778790"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 149 · function

```
bool operator !=(const CefPoint & a,const CefPoint & b)
```

AST · строки 149–151

```
150 Возвращает !(a == b)
```

<a id="sym-1778791"></a>

## CefRect::CefRect

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 158 · function

```
CefRect::CefRect()
```

AST · строки 158–158

```
158 Инициализирует — : cef_rect_t{}
158 Пустое тело функции.
```

<a id="sym-1778792"></a>

## CefRect::CefRect

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 159 · function

```
CefRect::CefRect(const cef_rect_t & r)
```

AST · строки 159–159

```
159 Инициализирует — : cef_rect_t(r)
159 Пустое тело функции.
```

<a id="sym-1778793"></a>

## CefRect::CefRect

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 160 · function

```
CefRect::CefRect(int x,int y,int width,int height)
```

AST · строки 160–161

```
161 Инициализирует — : cef_rect_t{x, y, width, height}
161 Пустое тело функции.
```

<a id="sym-1778794"></a>

## CefRect::IsEmpty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 163 · function

```
bool CefRect::IsEmpty() const
```

AST · строки 163–163

```
163 Возвращает width <= 0 || height <= 0
```

<a id="sym-1778795"></a>

## CefRect::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 164 · function

```
void CefRect::Set(int x_val,int y_val,int width_val,int height_val)
```

AST · строки 164–166

```
165 Операция — x = x_val, y = y_val, width = width_val, height = height_val
```

<a id="sym-1778796"></a>

## CefRect::Contains

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 173 · function

```
bool CefRect::Contains(int point_x,int point_y) const
```

AST · строки 173–176

```
174 Возвращает (point_x >= x) && (point_x < x + width) && (point_y >= y) && (point_y < y + height)
```

<a id="sym-1778797"></a>

## CefRect::Contains

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 177 · function

```
bool CefRect::Contains(const CefPoint & point) const
```

Возвращает результат Contains с аргументами point.x, point.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–179

```
178 Возвращает Contains(point.x, point.y)
```

<a id="sym-1778798"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 182 · function

```
bool operator ==(const CefRect & a,const CefRect & b)
```

AST · строки 182–184

```
183 Возвращает a.x == b.x && a.y == b.y && a.width == b.width && a.height == b.height
```

<a id="sym-1778799"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 186 · function

```
bool operator !=(const CefRect & a,const CefRect & b)
```

AST · строки 186–188

```
187 Возвращает !(a == b)
```

<a id="sym-1778800"></a>

## CefSize::CefSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 195 · function

```
CefSize::CefSize()
```

AST · строки 195–195

```
195 Инициализирует — : cef_size_t{}
195 Пустое тело функции.
```

<a id="sym-1778801"></a>

## CefSize::CefSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 196 · function

```
CefSize::CefSize(const cef_size_t & r)
```

AST · строки 196–196

```
196 Инициализирует — : cef_size_t(r)
196 Пустое тело функции.
```

<a id="sym-1778802"></a>

## CefSize::CefSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 197 · function

```
CefSize::CefSize(int width,int height)
```

AST · строки 197–197

```
197 Инициализирует — : cef_size_t{width, height}
197 Пустое тело функции.
```

<a id="sym-1778803"></a>

## CefSize::IsEmpty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 199 · function

```
bool CefSize::IsEmpty() const
```

AST · строки 199–199

```
199 Возвращает width <= 0 || height <= 0
```

<a id="sym-1778804"></a>

## CefSize::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 200 · function

```
void CefSize::Set(int width_val,int height_val)
```

AST · строки 200–202

```
201 Операция — width = width_val, height = height_val
```

<a id="sym-1778805"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 205 · function

```
bool operator ==(const CefSize & a,const CefSize & b)
```

AST · строки 205–207

```
206 Возвращает a.width == b.width && a.height == b.height
```

<a id="sym-1778806"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 209 · function

```
bool operator !=(const CefSize & a,const CefSize & b)
```

AST · строки 209–211

```
210 Возвращает !(a == b)
```

<a id="sym-1778807"></a>

## CefRange::CefRange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 218 · function

```
CefRange::CefRange()
```

AST · строки 218–218

```
218 Инициализирует — : cef_range_t{}
218 Пустое тело функции.
```

<a id="sym-1778808"></a>

## CefRange::CefRange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 219 · function

```
CefRange::CefRange(const cef_range_t & r)
```

AST · строки 219–219

```
219 Инициализирует — : cef_range_t(r)
219 Пустое тело функции.
```

<a id="sym-1778809"></a>

## CefRange::CefRange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 220 · function

```
CefRange::CefRange(uint32_t from,uint32_t to)
```

AST · строки 220–220

```
220 Инициализирует — : cef_range_t{from, to}
220 Пустое тело функции.
```

<a id="sym-1778810"></a>

## CefRange::InvalidRange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 222 · function

```
CefRange CefRange::InvalidRange()
```

AST · строки 222–225

```
223 Возвращает CefRange((std::numeric_limits<uint32_t>::max)(), (std::numeric_limits<uint32_t>::max)())
```

<a id="sym-1778811"></a>

## CefRange::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 227 · function

```
void CefRange::Set(int from_val,int to_val)
```

AST · строки 227–227

```
227 Операция — from = from_val, to = to_val
```

<a id="sym-1778812"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 230 · function

```
bool operator ==(const CefRange & a,const CefRange & b)
```

AST · строки 230–232

```
231 Возвращает a.from == b.from && a.to == b.to
```

<a id="sym-1778813"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 234 · function

```
bool operator !=(const CefRange & a,const CefRange & b)
```

AST · строки 234–236

```
235 Возвращает !(a == b)
```

<a id="sym-1778814"></a>

## CefInsets::CefInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 243 · function

```
CefInsets::CefInsets()
```

AST · строки 243–243

```
243 Инициализирует — : cef_insets_t{}
243 Пустое тело функции.
```

<a id="sym-1778815"></a>

## CefInsets::CefInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 244 · function

```
CefInsets::CefInsets(const cef_insets_t & r)
```

AST · строки 244–244

```
244 Инициализирует — : cef_insets_t(r)
244 Пустое тело функции.
```

<a id="sym-1778816"></a>

## CefInsets::CefInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 245 · function

```
CefInsets::CefInsets(int top,int left,int bottom,int right)
```

AST · строки 245–246

```
246 Инициализирует — : cef_insets_t{top, left, bottom, right}
246 Пустое тело функции.
```

<a id="sym-1778817"></a>

## CefInsets::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 248 · function

```
void CefInsets::Set(int top_val,int left_val,int bottom_val,int right_val)
```

AST · строки 248–250

```
249 Операция — top = top_val, left = left_val, bottom = bottom_val, right = right_val
```

<a id="sym-1778818"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 253 · function

```
bool operator ==(const CefInsets & a,const CefInsets & b)
```

AST · строки 253–256

```
254 Возвращает a.top == b.top && a.left == b.left && a.bottom == b.bottom && a.right == b.right
```

<a id="sym-1778819"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 258 · function

```
bool operator !=(const CefInsets & a,const CefInsets & b)
```

AST · строки 258–260

```
259 Возвращает !(a == b)
```

<a id="sym-1778820"></a>

## CefDraggableRegion::CefDraggableRegion

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 267 · function

```
CefDraggableRegion::CefDraggableRegion()
```

AST · строки 267–267

```
267 Инициализирует — : cef_draggable_region_t{}
267 Пустое тело функции.
```

<a id="sym-1778821"></a>

## CefDraggableRegion::CefDraggableRegion

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 268 · function

```
CefDraggableRegion::CefDraggableRegion(const cef_draggable_region_t & r)
```

AST · строки 268–269

```
269 Инициализирует — : cef_draggable_region_t(r)
269 Пустое тело функции.
```

<a id="sym-1778822"></a>

## CefDraggableRegion::CefDraggableRegion

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 270 · function

```
CefDraggableRegion::CefDraggableRegion(const cef_rect_t & bounds,bool draggable)
```

AST · строки 270–271

```
271 Инициализирует — : cef_draggable_region_t{bounds, draggable}
271 Пустое тело функции.
```

<a id="sym-1778823"></a>

## CefDraggableRegion::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 273 · function

```
void CefDraggableRegion::Set(const CefRect & bounds_val,bool draggable_val)
```

AST · строки 273–275

```
274 Операция — bounds = bounds_val, draggable = draggable_val
```

<a id="sym-1778824"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 278 · function

```
bool operator ==(const CefDraggableRegion & a,const CefDraggableRegion & b)
```

AST · строки 278–281

```
280 Возвращает a.bounds == b.bounds && a.draggable == b.draggable
```

<a id="sym-1778825"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 283 · function

```
bool operator !=(const CefDraggableRegion & a,const CefDraggableRegion & b)
```

AST · строки 283–286

```
285 Возвращает !(a == b)
```

<a id="sym-1778826"></a>

## CefScreenInfo::CefScreenInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 294 · function

```
CefScreenInfo::CefScreenInfo()
```

AST · строки 294–294

```
294 Инициализирует — : cef_screen_info_t{}
294 Пустое тело функции.
```

<a id="sym-1778827"></a>

## CefScreenInfo::CefScreenInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 295 · function

```
CefScreenInfo::CefScreenInfo(const cef_screen_info_t & r)
```

AST · строки 295–295

```
295 Инициализирует — : cef_screen_info_t(r)
295 Пустое тело функции.
```

<a id="sym-1778828"></a>

## CefScreenInfo::CefScreenInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 296 · function

```
CefScreenInfo::CefScreenInfo(float device_scale_factor,int depth,int depth_per_component,bool is_monochrome,const cef_rect_t & rect,const cef_rect_t & available_rect)
```

AST · строки 296–303

```
302 Инициализирует — : cef_screen_info_t{device_scale_factor, depth, depth_per_component, is_monochrome, rect, available_rect}
303 Пустое тело функции.
```

<a id="sym-1778829"></a>

## CefScreenInfo::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 305 · function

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

<a id="sym-1778830"></a>

## CefKeyEvent::CefKeyEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 325 · function

```
CefKeyEvent::CefKeyEvent()
```

AST · строки 325–325

```
325 Инициализирует — : cef_key_event_t{}
325 Пустое тело функции.
```

<a id="sym-1778831"></a>

## CefKeyEvent::CefKeyEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 326 · function

```
CefKeyEvent::CefKeyEvent(const cef_key_event_t & r)
```

AST · строки 326–326

```
326 Инициализирует — : cef_key_event_t(r)
326 Пустое тело функции.
```

<a id="sym-1778832"></a>

## CefMouseEvent::CefMouseEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 334 · function

```
CefMouseEvent::CefMouseEvent()
```

AST · строки 334–334

```
334 Инициализирует — : cef_mouse_event_t{}
334 Пустое тело функции.
```

<a id="sym-1778833"></a>

## CefMouseEvent::CefMouseEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 335 · function

```
CefMouseEvent::CefMouseEvent(const cef_mouse_event_t & r)
```

AST · строки 335–335

```
335 Инициализирует — : cef_mouse_event_t(r)
335 Пустое тело функции.
```

<a id="sym-1778834"></a>

## CefTouchEvent::CefTouchEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 343 · function

```
CefTouchEvent::CefTouchEvent()
```

AST · строки 343–343

```
343 Инициализирует — : cef_touch_event_t{}
343 Пустое тело функции.
```

<a id="sym-1778835"></a>

## CefTouchEvent::CefTouchEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 344 · function

```
CefTouchEvent::CefTouchEvent(const cef_touch_event_t & r)
```

AST · строки 344–344

```
344 Инициализирует — : cef_touch_event_t(r)
344 Пустое тело функции.
```

<a id="sym-1778836"></a>

## CefPopupFeatures::CefPopupFeatures

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 352 · function

```
CefPopupFeatures::CefPopupFeatures()
```

AST · строки 352–352

```
352 Инициализирует — : cef_popup_features_t{}
352 Пустое тело функции.
```

<a id="sym-1778837"></a>

## CefPopupFeatures::CefPopupFeatures

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 353 · function

```
CefPopupFeatures::CefPopupFeatures(const cef_popup_features_t & r)
```

AST · строки 353–353

```
353 Инициализирует — : cef_popup_features_t(r)
353 Пустое тело функции.
```

<a id="sym-1778838"></a>

## CefSettingsTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 359 · function

```
void CefSettingsTraits::init(struct_type * s)
```

AST · строки 359–359

```
359 Записывает в s->size значение sizeof(struct_type)
```

<a id="sym-1778839"></a>

## CefSettingsTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 361 · function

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

<a id="sym-1778840"></a>

## CefSettingsTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 379 · function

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

<a id="sym-1778841"></a>

## CefRequestContextSettingsTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 450 · function

```
void CefRequestContextSettingsTraits::init(struct_type * s)
```

AST · строки 450–450

```
450 Записывает в s->size значение sizeof(struct_type)
```

<a id="sym-1778842"></a>

## CefRequestContextSettingsTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 452 · function

```
void CefRequestContextSettingsTraits::clear(struct_type * s)
```

AST · строки 452–456

```
453 Вызывает cef_string_clear(&s->cache_path)
454 Вызывает cef_string_clear(&s->accept_language_list)
455 Вызывает cef_string_clear(&s->cookieable_schemes_list)
```

<a id="sym-1778843"></a>

## CefRequestContextSettingsTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 458 · function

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

<a id="sym-1778844"></a>

## CefBrowserSettingsTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 485 · function

```
void CefBrowserSettingsTraits::init(struct_type * s)
```

AST · строки 485–485

```
485 Записывает в s->size значение sizeof(struct_type)
```

<a id="sym-1778845"></a>

## CefBrowserSettingsTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 487 · function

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

<a id="sym-1778846"></a>

## CefBrowserSettingsTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 498 · function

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

<a id="sym-1778847"></a>

## CefURLPartsTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 560 · function

```
void CefURLPartsTraits::init(struct_type * s)
```

AST · строки 560–560

```
560 Пустое тело функции.
```

<a id="sym-1778848"></a>

## CefURLPartsTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 562 · function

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

<a id="sym-1778849"></a>

## CefURLPartsTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 575 · function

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

<a id="sym-1778850"></a>

## CefTouchHandleState::CefTouchHandleState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 604 · function

```
CefTouchHandleState::CefTouchHandleState()
```

AST · строки 604–604

```
604 Инициализирует — : cef_touch_handle_state_t{}
604 Пустое тело функции.
```

<a id="sym-1778851"></a>

## CefTouchHandleState::CefTouchHandleState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 605 · function

```
CefTouchHandleState::CefTouchHandleState(const cef_touch_handle_state_t & r)
```

AST · строки 605–606

```
606 Инициализирует — : cef_touch_handle_state_t(r)
606 Пустое тело функции.
```

<a id="sym-1778852"></a>

## CefCookieTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 612 · function

```
void CefCookieTraits::init(struct_type * s)
```

AST · строки 612–612

```
612 Пустое тело функции.
```

<a id="sym-1778853"></a>

## CefCookieTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 614 · function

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

<a id="sym-1778854"></a>

## CefCookieTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 621 · function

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

<a id="sym-1778855"></a>

## CefCursorInfo::CefCursorInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 649 · function

```
CefCursorInfo::CefCursorInfo()
```

AST · строки 649–649

```
649 Инициализирует — : cef_cursor_info_t{}
649 Пустое тело функции.
```

<a id="sym-1778856"></a>

## CefCursorInfo::CefCursorInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 650 · function

```
CefCursorInfo::CefCursorInfo(const cef_cursor_info_t & r)
```

AST · строки 650–650

```
650 Инициализирует — : cef_cursor_info_t(r)
650 Пустое тело функции.
```

<a id="sym-1778857"></a>

## CefPdfPrintSettingsTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 656 · function

```
void CefPdfPrintSettingsTraits::init(struct_type * s)
```

AST · строки 656–656

```
656 Пустое тело функции.
```

<a id="sym-1778858"></a>

## CefPdfPrintSettingsTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 658 · function

```
void CefPdfPrintSettingsTraits::clear(struct_type * s)
```

AST · строки 658–662

```
659 Вызывает cef_string_clear(&s->page_ranges)
660 Вызывает cef_string_clear(&s->header_template)
661 Вызывает cef_string_clear(&s->footer_template)
```

<a id="sym-1778859"></a>

## CefPdfPrintSettingsTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 664 · function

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

<a id="sym-1778860"></a>

## CefBoxLayoutSettings::CefBoxLayoutSettings

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 704 · function

```
CefBoxLayoutSettings::CefBoxLayoutSettings()
```

AST · строки 704–706

```
704 Инициализирует — : cef_box_layout_settings_t{}
705 Записывает в cross_axis_alignment значение CEF_AXIS_ALIGNMENT_STRETCH
```

<a id="sym-1778861"></a>

## CefBoxLayoutSettings::CefBoxLayoutSettings

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 707 · function

```
CefBoxLayoutSettings::CefBoxLayoutSettings(const cef_box_layout_settings_t & r)
```

AST · строки 707–708

```
708 Инициализирует — : cef_box_layout_settings_t(r)
708 Пустое тело функции.
```

<a id="sym-1778862"></a>

## CefCompositionUnderline::CefCompositionUnderline

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 716 · function

```
CefCompositionUnderline::CefCompositionUnderline()
```

AST · строки 716–716

```
716 Инициализирует — : cef_composition_underline_t{}
716 Пустое тело функции.
```

<a id="sym-1778863"></a>

## CefCompositionUnderline::CefCompositionUnderline

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 717 · function

```
CefCompositionUnderline::CefCompositionUnderline(const cef_composition_underline_t & r)
```

AST · строки 717–718

```
718 Инициализирует — : cef_composition_underline_t(r)
718 Пустое тело функции.
```

<a id="sym-1778864"></a>

## CefAudioParameters::CefAudioParameters

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 726 · function

```
CefAudioParameters::CefAudioParameters()
```

AST · строки 726–726

```
726 Инициализирует — : cef_audio_parameters_t{}
726 Пустое тело функции.
```

<a id="sym-1778865"></a>

## CefAudioParameters::CefAudioParameters

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 727 · function

```
CefAudioParameters::CefAudioParameters(const cef_audio_parameters_t & r)
```

AST · строки 727–728

```
728 Инициализирует — : cef_audio_parameters_t(r)
728 Пустое тело функции.
```

<a id="sym-1778866"></a>

## CefMediaSinkDeviceInfoTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 734 · function

```
void CefMediaSinkDeviceInfoTraits::init(struct_type * s)
```

AST · строки 734–734

```
734 Пустое тело функции.
```

<a id="sym-1778867"></a>

## CefMediaSinkDeviceInfoTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 736 · function

```
void CefMediaSinkDeviceInfoTraits::clear(struct_type * s)
```

AST · строки 736–739

```
737 Вызывает cef_string_clear(&s->ip_address)
738 Вызывает cef_string_clear(&s->model_name)
```

<a id="sym-1778868"></a>

## CefMediaSinkDeviceInfoTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 741 · function

```
void CefMediaSinkDeviceInfoTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 741–749

```
744 Вызывает cef_string_set(src->ip_address.str, src->ip_address.length, &target->ip_address, copy)
746 Записывает в target->port значение src->port
747 Вызывает cef_string_set(src->model_name.str, src->model_name.length, &target->model_name, copy)
```

<a id="sym-1778869"></a>

## CefAcceleratedPaintInfo::CefAcceleratedPaintInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 762 · function

```
CefAcceleratedPaintInfo::CefAcceleratedPaintInfo()
```

AST · строки 762–762

```
762 Инициализирует — : cef_accelerated_paint_info_t{}
762 Пустое тело функции.
```

<a id="sym-1778870"></a>

## CefAcceleratedPaintInfo::CefAcceleratedPaintInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 763 · function

```
CefAcceleratedPaintInfo::CefAcceleratedPaintInfo(const cef_accelerated_paint_info_t & r)
```

AST · строки 763–764

```
764 Инициализирует — : cef_accelerated_paint_info_t(r)
764 Пустое тело функции.
```

<a id="sym-1778871"></a>

## CefTaskInfoTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 770 · function

```
void CefTaskInfoTraits::init(struct_type * s)
```

AST · строки 770–770

```
770 Пустое тело функции.
```

<a id="sym-1778872"></a>

## CefTaskInfoTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 772 · function

```
void CefTaskInfoTraits::clear(struct_type * s)
```

Передаёт управление cef_string_clear с аргументами &s->title. Сам вызов записан как отдельная инструкция.

AST · строки 772–772

```
772 Вызывает cef_string_clear(&s->title)
```

<a id="sym-1778873"></a>

## CefTaskInfoTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 774 · function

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

<a id="sym-1778874"></a>

## CefLinuxWindowPropertiesTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 797 · function

```
void CefLinuxWindowPropertiesTraits::init(struct_type * s)
```

AST · строки 797–797

```
797 Пустое тело функции.
```

<a id="sym-1778875"></a>

## CefLinuxWindowPropertiesTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 799 · function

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

<a id="sym-1778876"></a>

## CefLinuxWindowPropertiesTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_types_wrappers.h, строка 806 · function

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

<a id="sym-1778877"></a>

## CefMainArgs::CefMainArgs

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 48 · function

```
CefMainArgs::CefMainArgs()
```

AST · строки 48–48

```
48 Инициализирует — : cef_main_args_t{}
48 Пустое тело функции.
```

<a id="sym-1778878"></a>

## CefMainArgs::CefMainArgs

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 49 · function

```
CefMainArgs::CefMainArgs(const cef_main_args_t & r)
```

AST · строки 49–49

```
49 Инициализирует — : cef_main_args_t(r)
49 Пустое тело функции.
```

<a id="sym-1778879"></a>

## CefMainArgs::CefMainArgs

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 50 · function

```
CefMainArgs::CefMainArgs(HINSTANCE hInstance)
```

AST · строки 50–50

```
50 Инициализирует — : cef_main_args_t{hInstance}
50 Пустое тело функции.
```

<a id="sym-1778880"></a>

## CefWindowInfoTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 56 · function

```
void CefWindowInfoTraits::init(struct_type * s)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1778881"></a>

## CefWindowInfoTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 58 · function

```
void CefWindowInfoTraits::clear(struct_type * s)
```

Передаёт управление cef_string_clear с аргументами &s->window_name. Сам вызов записан как отдельная инструкция.

AST · строки 58–60

```
59 Вызывает cef_string_clear(&s->window_name)
```

<a id="sym-1778882"></a>

## CefWindowInfoTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 62 · function

```
void CefWindowInfoTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 62–77

```
65 Записывает в target->ex_style значение src->ex_style
66 Вызывает cef_string_set(src->window_name.str, src->window_name.length, &target->window_name, copy)
68 Записывает в target->style значение src->style
69 Записывает в target->bounds значение src->bounds
70 Записывает в target->parent_window значение src->parent_window
71 Записывает в target->menu значение src->menu
72 Записывает в target->windowless_rendering_enabled значение src->windowless_rendering_enabled
73 Записывает в target->shared_texture_enabled значение src->shared_texture_enabled
74 Записывает в target->external_begin_frame_enabled значение src->external_begin_frame_enabled
75 Записывает в target->window значение src->window
76 Записывает в target->runtime_style значение src->runtime_style
```

<a id="sym-1778883"></a>

## CefWindowInfo::CefWindowInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 87 · function

```
CefWindowInfo::CefWindowInfo()
```

AST · строки 87–87

```
87 Инициализирует — : parent()
87 Пустое тело функции.
```

<a id="sym-1778884"></a>

## CefWindowInfo::CefWindowInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 88 · function

```
CefWindowInfo::CefWindowInfo(const cef_window_info_t & r)
```

AST · строки 88–88

```
88 Инициализирует — : parent(r)
88 Пустое тело функции.
```

<a id="sym-1778885"></a>

## CefWindowInfo::CefWindowInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 89 · function

```
CefWindowInfo::CefWindowInfo(const CefWindowInfo & r)
```

AST · строки 89–89

```
89 Инициализирует — : parent(r)
89 Пустое тело функции.
```

<a id="sym-1778886"></a>

## CefWindowInfo::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 91 · prototype

```
CefWindowInfo & CefWindowInfo::operator =(const CefWindowInfo &)
```

Явное объявление · строки 91–91

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1778887"></a>

## CefWindowInfo::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 92 · prototype

```
CefWindowInfo & CefWindowInfo::operator =(CefWindowInfo &&)
```

Явное объявление · строки 92–92

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1778888"></a>

## CefWindowInfo::SetAsChild

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 97 · function

```
void CefWindowInfo::SetAsChild(CefWindowHandle parent,const CefRect & windowBounds)
```

AST · строки 97–102

```
98 Записывает в style значение WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS | WS_TABSTOP | WS_VISIBLE
100 Записывает в parent_window значение parent
101 Записывает в bounds значение windowBounds
```

<a id="sym-1778889"></a>

## CefWindowInfo::SetAsPopup

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 107 · function

```
void CefWindowInfo::SetAsPopup(CefWindowHandle parent,const CefString & windowName)
```

AST · строки 107–117

```
108 Записывает в style значение WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_CLIPSIBLINGS | WS_VISIBLE
110 Записывает в parent_window значение parent
111 Записывает в bounds.x значение CW_USEDEFAULT
112 Записывает в bounds.y значение CW_USEDEFAULT
113 Записывает в bounds.width значение CW_USEDEFAULT
114 Записывает в bounds.height значение CW_USEDEFAULT
116 Вызывает cef_string_copy(windowName.c_str(), windowName.length(), &window_name)
```

<a id="sym-1778890"></a>

## CefWindowInfo::SetAsWindowless

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 131 · function

```
void CefWindowInfo::SetAsWindowless(CefWindowHandle parent)
```

AST · строки 131–135

```
132 Записывает в windowless_rendering_enabled значение TRUE
133 Записывает в parent_window значение parent
134 Записывает в runtime_style значение CEF_RUNTIME_STYLE_ALLOY
```

<a id="sym-1778891"></a>

## CefRunWinMainWithPreferredStackSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 166 · prototype

```
int CefRunWinMainWithPreferredStackSize(wWinMainPtr wWinMain,HINSTANCE hInstance,LPWSTR lpCmdLine,int nCmdShow)
```

Комментарий исходника

```

Run the main thread on 32-bit Windows using a fiber with the preferred 4MiB
stack size. This function must be called at the top of the executable entry
point function (`main()` or `wWinMain()`). It is used in combination with
the initial stack size of 0.5MiB configured via the `/STACK:0x80000` linker
flag on executable targets. This saves significant memory on threads (like
those in the Windows thread pool, and others) whose stack size can only be
controlled via the linker flag.

CEF's main thread needs at least a 1.5 MiB stack size in order to avoid
stack overflow crashes. However, if this is set in the PE file then other
threads get this size as well, leading to address-space exhaustion in 32-bit
CEF. This function uses fibers to switch the main thread to a 4 MiB stack
(roughly the same effective size as the 64-bit build's 8 MiB stack) before
running any other code.

Choose the function variant that matches the entry point function type used
by the executable. Reusing the entry point minimizes confusion when
examining call stacks in crash reports.

If this function is already running on the fiber it will return -1
immediately, meaning that execution should proceed with the remainder of the
entry point function. Otherwise, this function will block until the entry
point function has completed execution on the fiber and then return a result
>= 0, meaning that the entry point function should return the result
immediately without proceeding with execution.
```

<a id="sym-1778892"></a>

## CefRunMainWithPreferredStackSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 170 · prototype

```
int CefRunMainWithPreferredStackSize(mainPtr main,int argc,char * argv[])
```

Реализация для этой записи пока не установлена.

<a id="sym-1778893"></a>

## CefSetOSModalLoop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/internal/cef_win.h, строка 177 · prototype

```
void CefSetOSModalLoop(bool osModalLoop)
```

Комментарий исходника

```

Set to true before calling Windows APIs like TrackPopupMenu that enter a
modal message loop. Set to false after exiting the modal message loop.
```

<a id="sym-1778894"></a>

## CefExecuteJavaScriptWithUserGestureForTests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_test_helpers.h, строка 58 · prototype

```
void CefExecuteJavaScriptWithUserGestureForTests(CefRefPtr<CefFrame> frame,const CefString & javascript)
```

Комментарий исходника

```
--cef(optional_param=javascript)--
```

<a id="sym-1778895"></a>

## CefSetDataDirectoryForTests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_test_helpers.h, строка 68 · prototype

```
void CefSetDataDirectoryForTests(const CefString & dir)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778896"></a>

## CefIsFeatureEnabledForTests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_test_helpers.h, строка 76 · prototype

```
bool CefIsFeatureEnabledForTests(const CefString & feature_name)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778897"></a>

## CefTestServer::CreateAndStart

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_test_server.h, строка 89 · prototype

```
CefRefPtr<CefTestServer> CefTestServer::CreateAndStart(uint16_t port,bool https_server,cef_test_cert_type_t https_cert_type,CefRefPtr<CefTestServerHandler> handler)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778898"></a>

## CefTestServer::Stop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_test_server.h, строка 101 · prototype

```
void CefTestServer::Stop()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778899"></a>

## CefTestServer::GetOrigin

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_test_server.h, строка 108 · prototype

```
CefString CefTestServer::GetOrigin()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778900"></a>

## CefTestServerHandler::OnTestServerRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_test_server.h, строка 127 · prototype

```
bool CefTestServerHandler::OnTestServerRequest(CefRefPtr<CefTestServer> server,CefRefPtr<CefRequest> request,CefRefPtr<CefTestServerConnection> connection)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778901"></a>

## CefTestServerConnection::SendHttp200Response

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_test_server.h, строка 150 · prototype

```
void CefTestServerConnection::SendHttp200Response(const CefString & content_type,const void * data,size_t data_size)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778902"></a>

## CefTestServerConnection::SendHttp404Response

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_test_server.h, строка 159 · prototype

```
void CefTestServerConnection::SendHttp404Response()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778903"></a>

## CefTestServerConnection::SendHttp500Response

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_test_server.h, строка 167 · prototype

```
void CefTestServerConnection::SendHttp500Response(const CefString & error_message)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778904"></a>

## CefTestServerConnection::SendHttpResponse

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_test_server.h, строка 178 · prototype

```
void CefTestServerConnection::SendHttpResponse(int response_code,const CefString & content_type,const void * data,size_t data_size,const HeaderMap & extra_headers)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778905"></a>

## CefTranslatorTest::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 93 · prototype

```
CefRefPtr<CefTranslatorTest> CefTranslatorTest::Create()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778906"></a>

## CefTranslatorTest::GetVoid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 101 · prototype

```
void CefTranslatorTest::GetVoid()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778907"></a>

## CefTranslatorTest::GetBool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 107 · prototype

```
bool CefTranslatorTest::GetBool()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778908"></a>

## CefTranslatorTest::GetInt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 113 · prototype

```
int CefTranslatorTest::GetInt()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778909"></a>

## CefTranslatorTest::GetDouble

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 119 · prototype

```
double CefTranslatorTest::GetDouble()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778910"></a>

## CefTranslatorTest::GetLong

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 125 · prototype

```
long CefTranslatorTest::GetLong()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778911"></a>

## CefTranslatorTest::GetSizet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 131 · prototype

```
size_t CefTranslatorTest::GetSizet()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778912"></a>

## CefTranslatorTest::SetVoid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 137 · prototype

```
bool CefTranslatorTest::SetVoid()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778913"></a>

## CefTranslatorTest::SetBool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 143 · prototype

```
bool CefTranslatorTest::SetBool(bool val)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778914"></a>

## CefTranslatorTest::SetInt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 149 · prototype

```
bool CefTranslatorTest::SetInt(int val)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778915"></a>

## CefTranslatorTest::SetDouble

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 155 · prototype

```
bool CefTranslatorTest::SetDouble(double val)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778916"></a>

## CefTranslatorTest::SetLong

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 161 · prototype

```
bool CefTranslatorTest::SetLong(long val)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778917"></a>

## CefTranslatorTest::SetSizet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 167 · prototype

```
bool CefTranslatorTest::SetSizet(size_t val)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778918"></a>

## CefTranslatorTest::SetIntList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 178 · prototype

```
bool CefTranslatorTest::SetIntList(const std::vector<int> & val)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778919"></a>

## CefTranslatorTest::GetIntListByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 184 · prototype

```
bool CefTranslatorTest::GetIntListByRef(IntList & val)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778920"></a>

## CefTranslatorTest::GetIntListSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 190 · prototype

```
size_t CefTranslatorTest::GetIntListSize()
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778921"></a>

## CefTranslatorTest::GetString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 198 · prototype

```
CefString CefTranslatorTest::GetString()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778922"></a>

## CefTranslatorTest::SetString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 204 · prototype

```
bool CefTranslatorTest::SetString(const CefString & val)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778923"></a>

## CefTranslatorTest::GetStringByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 210 · prototype

```
void CefTranslatorTest::GetStringByRef(CefString & val)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778924"></a>

## CefTranslatorTest::SetStringList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 221 · prototype

```
bool CefTranslatorTest::SetStringList(const std::vector<CefString> & val)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778925"></a>

## CefTranslatorTest::GetStringListByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 227 · prototype

```
bool CefTranslatorTest::GetStringListByRef(StringList & val)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778926"></a>

## CefTranslatorTest::SetStringMap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 238 · prototype

```
bool CefTranslatorTest::SetStringMap(const StringMap & val)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778927"></a>

## CefTranslatorTest::GetStringMapByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 244 · prototype

```
bool CefTranslatorTest::GetStringMapByRef(std::map<CefString,CefString> & val)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778928"></a>

## CefTranslatorTest::SetStringMultimap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 255 · prototype

```
bool CefTranslatorTest::SetStringMultimap(const std::multimap<CefString,CefString> & val)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778929"></a>

## CefTranslatorTest::GetStringMultimapByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 262 · prototype

```
bool CefTranslatorTest::GetStringMultimapByRef(StringMultimap & val)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778930"></a>

## CefTranslatorTest::GetPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 270 · prototype

```
CefPoint CefTranslatorTest::GetPoint()
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778931"></a>

## CefTranslatorTest::SetPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 276 · prototype

```
bool CefTranslatorTest::SetPoint(const CefPoint & val)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778932"></a>

## CefTranslatorTest::GetPointByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 282 · prototype

```
void CefTranslatorTest::GetPointByRef(CefPoint & val)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778933"></a>

## CefTranslatorTest::SetPointList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 293 · prototype

```
bool CefTranslatorTest::SetPointList(const std::vector<CefPoint> & val)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778934"></a>

## CefTranslatorTest::GetPointListByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 299 · prototype

```
bool CefTranslatorTest::GetPointListByRef(PointList & val)
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778935"></a>

## CefTranslatorTest::GetPointListSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 305 · prototype

```
size_t CefTranslatorTest::GetPointListSize()
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778936"></a>

## CefTranslatorTest::GetRefPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 313 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibrary> CefTranslatorTest::GetRefPtrLibrary(int val)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778937"></a>

## CefTranslatorTest::SetRefPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 322 · prototype

```
int CefTranslatorTest::SetRefPtrLibrary(CefRefPtr<CefTranslatorTestRefPtrLibrary> val)
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778938"></a>

## CefTranslatorTest::SetRefPtrLibraryAndReturn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 330 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibrary> CefTranslatorTest::SetRefPtrLibraryAndReturn(CefRefPtr<CefTranslatorTestRefPtrLibrary> val)
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778939"></a>

## CefTranslatorTest::SetChildRefPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 339 · prototype

```
int CefTranslatorTest::SetChildRefPtrLibrary(CefRefPtr<CefTranslatorTestRefPtrLibraryChild> val)
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778940"></a>

## CefTranslatorTest::SetChildRefPtrLibraryAndReturnParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 348 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibrary> CefTranslatorTest::SetChildRefPtrLibraryAndReturnParent(CefRefPtr<CefTranslatorTestRefPtrLibraryChild> val)
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778941"></a>

## CefTranslatorTest::SetRefPtrLibraryList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 361 · prototype

```
bool CefTranslatorTest::SetRefPtrLibraryList(const std::vector<CefRefPtr<CefTranslatorTestRefPtrLibrary>> & val,int val1,int val2)
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778942"></a>

## CefTranslatorTest::GetRefPtrLibraryListByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 370 · prototype

```
bool CefTranslatorTest::GetRefPtrLibraryListByRef(RefPtrLibraryList & val,int val1,int val2)
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778943"></a>

## CefTranslatorTest::GetRefPtrLibraryListSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 378 · prototype

```
size_t CefTranslatorTest::GetRefPtrLibraryListSize()
```

Явное объявление · строки 378–378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778944"></a>

## CefTranslatorTest::SetRefPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 388 · prototype

```
int CefTranslatorTest::SetRefPtrClient(CefRefPtr<CefTranslatorTestRefPtrClient> val)
```

Явное объявление · строки 388–388

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778945"></a>

## CefTranslatorTest::SetRefPtrClientAndReturn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 395 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrClient> CefTranslatorTest::SetRefPtrClientAndReturn(CefRefPtr<CefTranslatorTestRefPtrClient> val)
```

Явное объявление · строки 395–395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778946"></a>

## CefTranslatorTest::SetChildRefPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 404 · prototype

```
int CefTranslatorTest::SetChildRefPtrClient(CefRefPtr<CefTranslatorTestRefPtrClientChild> val)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778947"></a>

## CefTranslatorTest::SetChildRefPtrClientAndReturnParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 413 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrClient> CefTranslatorTest::SetChildRefPtrClientAndReturnParent(CefRefPtr<CefTranslatorTestRefPtrClientChild> val)
```

Явное объявление · строки 413–413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778948"></a>

## CefTranslatorTest::SetRefPtrClientList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 426 · prototype

```
bool CefTranslatorTest::SetRefPtrClientList(const std::vector<CefRefPtr<CefTranslatorTestRefPtrClient>> & val,int val1,int val2)
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778949"></a>

## CefTranslatorTest::GetRefPtrClientListByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 435 · prototype

```
bool CefTranslatorTest::GetRefPtrClientListByRef(RefPtrClientList & val,CefRefPtr<CefTranslatorTestRefPtrClient> val1,CefRefPtr<CefTranslatorTestRefPtrClient> val2)
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778950"></a>

## CefTranslatorTest::GetRefPtrClientListSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 444 · prototype

```
size_t CefTranslatorTest::GetRefPtrClientListSize()
```

Явное объявление · строки 444–444

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778951"></a>

## CefTranslatorTest::GetOwnPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 452 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibrary> CefTranslatorTest::GetOwnPtrLibrary(int val)
```

Явное объявление · строки 452–452

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778952"></a>

## CefTranslatorTest::SetOwnPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 461 · prototype

```
int CefTranslatorTest::SetOwnPtrLibrary(CefOwnPtr<CefTranslatorTestScopedLibrary> val)
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778953"></a>

## CefTranslatorTest::SetOwnPtrLibraryAndReturn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 469 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibrary> CefTranslatorTest::SetOwnPtrLibraryAndReturn(CefOwnPtr<CefTranslatorTestScopedLibrary> val)
```

Явное объявление · строки 469–469

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778954"></a>

## CefTranslatorTest::SetChildOwnPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 478 · prototype

```
int CefTranslatorTest::SetChildOwnPtrLibrary(CefOwnPtr<CefTranslatorTestScopedLibraryChild> val)
```

Явное объявление · строки 478–478

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778955"></a>

## CefTranslatorTest::SetChildOwnPtrLibraryAndReturnParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 487 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibrary> CefTranslatorTest::SetChildOwnPtrLibraryAndReturnParent(CefOwnPtr<CefTranslatorTestScopedLibraryChild> val)
```

Явное объявление · строки 487–487

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778956"></a>

## CefTranslatorTest::SetOwnPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 498 · prototype

```
int CefTranslatorTest::SetOwnPtrClient(CefOwnPtr<CefTranslatorTestScopedClient> val)
```

Явное объявление · строки 498–498

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778957"></a>

## CefTranslatorTest::SetOwnPtrClientAndReturn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 505 · prototype

```
CefOwnPtr<CefTranslatorTestScopedClient> CefTranslatorTest::SetOwnPtrClientAndReturn(CefOwnPtr<CefTranslatorTestScopedClient> val)
```

Явное объявление · строки 505–505

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778958"></a>

## CefTranslatorTest::SetChildOwnPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 514 · prototype

```
int CefTranslatorTest::SetChildOwnPtrClient(CefOwnPtr<CefTranslatorTestScopedClientChild> val)
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778959"></a>

## CefTranslatorTest::SetChildOwnPtrClientAndReturnParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 523 · prototype

```
CefOwnPtr<CefTranslatorTestScopedClient> CefTranslatorTest::SetChildOwnPtrClientAndReturnParent(CefOwnPtr<CefTranslatorTestScopedClientChild> val)
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778960"></a>

## CefTranslatorTest::SetRawPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 534 · prototype

```
int CefTranslatorTest::SetRawPtrLibrary(CefRawPtr<CefTranslatorTestScopedLibrary> val)
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778961"></a>

## CefTranslatorTest::SetChildRawPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 543 · prototype

```
int CefTranslatorTest::SetChildRawPtrLibrary(CefRawPtr<CefTranslatorTestScopedLibraryChild> val)
```

Явное объявление · строки 543–543

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778962"></a>

## CefTranslatorTest::SetRawPtrLibraryList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 556 · prototype

```
bool CefTranslatorTest::SetRawPtrLibraryList(const std::vector<CefRawPtr<CefTranslatorTestScopedLibrary>> & val,int val1,int val2)
```

Явное объявление · строки 556–556

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778963"></a>

## CefTranslatorTest::SetRawPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 569 · prototype

```
int CefTranslatorTest::SetRawPtrClient(CefRawPtr<CefTranslatorTestScopedClient> val)
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778964"></a>

## CefTranslatorTest::SetChildRawPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 577 · prototype

```
int CefTranslatorTest::SetChildRawPtrClient(CefRawPtr<CefTranslatorTestScopedClientChild> val)
```

Явное объявление · строки 577–577

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778965"></a>

## CefTranslatorTest::SetRawPtrClientList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 590 · prototype

```
bool CefTranslatorTest::SetRawPtrClientList(const std::vector<CefRawPtr<CefTranslatorTestScopedClient>> & val,int val1,int val2)
```

Явное объявление · строки 590–590

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778966"></a>

## CefTranslatorTestRefPtrLibrary::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 606 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibrary> CefTranslatorTestRefPtrLibrary::Create(int value)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778967"></a>

## CefTranslatorTestRefPtrLibrary::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 612 · prototype

```
int CefTranslatorTestRefPtrLibrary::GetValue()
```

Явное объявление · строки 612–612

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778968"></a>

## CefTranslatorTestRefPtrLibrary::SetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 618 · prototype

```
void CefTranslatorTestRefPtrLibrary::SetValue(int value)
```

Явное объявление · строки 618–618

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778969"></a>

## CefTranslatorTestRefPtrLibraryChild::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 632 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibraryChild> CefTranslatorTestRefPtrLibraryChild::Create(int value,int other_value)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778970"></a>

## CefTranslatorTestRefPtrLibraryChild::GetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 639 · prototype

```
int CefTranslatorTestRefPtrLibraryChild::GetOtherValue()
```

Явное объявление · строки 639–639

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778971"></a>

## CefTranslatorTestRefPtrLibraryChild::SetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 645 · prototype

```
void CefTranslatorTestRefPtrLibraryChild::SetOtherValue(int value)
```

Явное объявление · строки 645–645

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778972"></a>

## CefTranslatorTestRefPtrLibraryChildChild::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 660 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibraryChildChild> CefTranslatorTestRefPtrLibraryChildChild::Create(int value,int other_value,int other_other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778973"></a>

## CefTranslatorTestRefPtrLibraryChildChild::GetOtherOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 666 · prototype

```
int CefTranslatorTestRefPtrLibraryChildChild::GetOtherOtherValue()
```

Явное объявление · строки 666–666

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778974"></a>

## CefTranslatorTestRefPtrLibraryChildChild::SetOtherOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 672 · prototype

```
void CefTranslatorTestRefPtrLibraryChildChild::SetOtherOtherValue(int value)
```

Явное объявление · строки 672–672

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778975"></a>

## CefTranslatorTestRefPtrClient::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 685 · prototype

```
int CefTranslatorTestRefPtrClient::GetValue()
```

Явное объявление · строки 685–685

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778976"></a>

## CefTranslatorTestRefPtrClientChild::GetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 699 · prototype

```
int CefTranslatorTestRefPtrClientChild::GetOtherValue()
```

Явное объявление · строки 699–699

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778977"></a>

## CefTranslatorTestScopedLibrary::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 712 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibrary> CefTranslatorTestScopedLibrary::Create(int value)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778978"></a>

## CefTranslatorTestScopedLibrary::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 718 · prototype

```
int CefTranslatorTestScopedLibrary::GetValue()
```

Явное объявление · строки 718–718

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778979"></a>

## CefTranslatorTestScopedLibrary::SetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 724 · prototype

```
void CefTranslatorTestScopedLibrary::SetValue(int value)
```

Явное объявление · строки 724–724

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778980"></a>

## CefTranslatorTestScopedLibraryChild::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 738 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibraryChild> CefTranslatorTestScopedLibraryChild::Create(int value,int other_value)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778981"></a>

## CefTranslatorTestScopedLibraryChild::GetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 745 · prototype

```
int CefTranslatorTestScopedLibraryChild::GetOtherValue()
```

Явное объявление · строки 745–745

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778982"></a>

## CefTranslatorTestScopedLibraryChild::SetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 751 · prototype

```
void CefTranslatorTestScopedLibraryChild::SetOtherValue(int value)
```

Явное объявление · строки 751–751

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778983"></a>

## CefTranslatorTestScopedLibraryChildChild::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 766 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibraryChildChild> CefTranslatorTestScopedLibraryChildChild::Create(int value,int other_value,int other_other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1778984"></a>

## CefTranslatorTestScopedLibraryChildChild::GetOtherOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 772 · prototype

```
int CefTranslatorTestScopedLibraryChildChild::GetOtherOtherValue()
```

Явное объявление · строки 772–772

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778985"></a>

## CefTranslatorTestScopedLibraryChildChild::SetOtherOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 778 · prototype

```
void CefTranslatorTestScopedLibraryChildChild::SetOtherOtherValue(int value)
```

Явное объявление · строки 778–778

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778986"></a>

## CefTranslatorTestScopedClient::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 791 · prototype

```
int CefTranslatorTestScopedClient::GetValue()
```

Явное объявление · строки 791–791

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778987"></a>

## CefTranslatorTestScopedClientChild::GetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/test/cef_translator_test.h, строка 805 · prototype

```
int CefTranslatorTestScopedClientChild::GetOtherValue()
```

Явное объявление · строки 805–805

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778988"></a>

## CefBoxLayout::SetFlexForView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/views/cef_box_layout.h, строка 64 · prototype

```
void CefBoxLayout::SetFlexForView(CefRefPtr<CefView> view,int flex)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778989"></a>

## CefBoxLayout::ClearFlexForView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/views/cef_box_layout.h, строка 71 · prototype

```
void CefBoxLayout::ClearFlexForView(CefRefPtr<CefView> view)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778990"></a>

## CefBrowserView::CreateBrowserView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/views/cef_browser_view.h, строка 62 · prototype

```
CefRefPtr<CefBrowserView> CefBrowserView::CreateBrowserView(CefRefPtr<CefClient> client,const CefString & url,const CefBrowserSettings & settings,CefRefPtr<CefDictionaryValue> extra_info,CefRefPtr<CefRequestContext> request_context,CefRefPtr<CefBrowserViewDelegate> delegate)
```

Комментарий исходника

```
--cef(optional_param=client,optional_param=url,
optional_param=request_context,optional_param=delegate,
optional_param=extra_info)--
```

<a id="sym-1778991"></a>

## CefBrowserView::GetForBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/views/cef_browser_view.h, строка 74 · prototype

```
CefRefPtr<CefBrowserView> CefBrowserView::GetForBrowser(CefRefPtr<CefBrowser> browser)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1778992"></a>

## CefBrowserView::GetBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/views/cef_browser_view.h, строка 81 · prototype

```
CefRefPtr<CefBrowser> CefBrowserView::GetBrowser()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778993"></a>

## CefBrowserView::GetChromeToolbar

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/views/cef_browser_view.h, строка 92 · prototype

```
CefRefPtr<CefView> CefBrowserView::GetChromeToolbar()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778994"></a>

## CefBrowserView::SetPreferAccelerators

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/views/cef_browser_view.h, строка 109 · prototype

```
void CefBrowserView::SetPreferAccelerators(bool prefer_accelerators)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778995"></a>

## CefBrowserView::GetRuntimeStyle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/views/cef_browser_view.h, строка 116 · prototype

```
cef_runtime_style_t CefBrowserView::GetRuntimeStyle()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1778996"></a>

## CefBrowserViewDelegate::OnBrowserCreated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/views/cef_browser_view_delegate.h, строка 64 · function

```
void CefBrowserViewDelegate::OnBrowserCreated(CefRefPtr<CefBrowserView> browser_view,CefRefPtr<CefBrowser> browser)
```

AST · строки 64–65

```
65 Пустое тело функции.
```

<a id="sym-1778997"></a>

## CefBrowserViewDelegate::OnBrowserDestroyed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/views/cef_browser_view_delegate.h, строка 74 · function

```
void CefBrowserViewDelegate::OnBrowserDestroyed(CefRefPtr<CefBrowserView> browser_view,CefRefPtr<CefBrowser> browser)
```

AST · строки 74–75

```
75 Пустое тело функции.
```

<a id="sym-1778998"></a>

## CefBrowserViewDelegate::GetDelegateForPopupBrowserView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/views/cef_browser_view_delegate.h, строка 85 · function

```
CefRefPtr<CefBrowserViewDelegate> CefBrowserViewDelegate::GetDelegateForPopupBrowserView(CefRefPtr<CefBrowserView> browser_view,const CefBrowserSettings & settings,CefRefPtr<CefClient> client,bool is_devtools)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 85–91

```
90 Возвращает this
```

<a id="sym-1778999"></a>

## CefBrowserViewDelegate::OnPopupBrowserViewCreated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/views/cef_browser_view_delegate.h, строка 103 · function

```
bool CefBrowserViewDelegate::OnPopupBrowserViewCreated(CefRefPtr<CefBrowserView> browser_view,CefRefPtr<CefBrowserView> popup_browser_view,bool is_devtools)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–108

```
107 Возвращает false
```

<a id="sym-1779000"></a>

## CefBrowserViewDelegate::GetChromeToolbarType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_windowsarm64/include/views/cef_browser_view_delegate.h, строка 116 · function

```
ChromeToolbarType CefBrowserViewDelegate::GetChromeToolbarType(CefRefPtr<CefBrowserView> browser_view)
```

AST · строки 116–119

```
118 Возвращает CEF_CTT_NONE
```

