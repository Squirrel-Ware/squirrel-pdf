Unicode true
ManifestDPIAware true
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetCompressorDictSize 32
!include "MUI2.nsh"
!include "x64.nsh"
!include "WinVer.nsh"
!include "Sections.nsh"
!define APP "Squirrel PDF"
!define PROG "SquirrelPDF.Document"
!define CAP "Software\SquirrelPDF\Capabilities"
!define ARP "Software\Microsoft\Windows\CurrentVersion\Uninstall\SquirrelPDF"
Name "${APP} 0.8.1"
InstallDir "$LOCALAPPDATA\Programs\Squirrel PDF"
OutFile "../../Squirrel-PDF-0.8.1-Setup-x64.exe"
BrandingText "Squirrel PDF   •   0.8.1"
VIProductVersion "0.8.1.0"
VIAddVersionKey "CompanyName" "Squirrel-Ware"
VIAddVersionKey "ProductName" "Squirrel PDF"
VIAddVersionKey "FileDescription" "Squirrel PDF Setup"
VIAddVersionKey "LegalCopyright" "Squirrel PDF contributors"
VIAddVersionKey "FileVersion" "0.8.1"
VIAddVersionKey "ProductVersion" "0.8.1"
!define MUI_ICON "../squirrel.ico"
!define MUI_UNICON "../squirrel.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "side.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "side.bmp"
!define MUI_ABORTWARNING
!define MUI_LANGDLL_REGISTRY_ROOT "HKCU"
!define MUI_LANGDLL_REGISTRY_KEY "Software\SquirrelPDF"
!define MUI_LANGDLL_REGISTRY_VALUENAME "SetupLanguage"
!insertmacro MUI_RESERVEFILE_LANGDLL
!define MUI_WELCOMEPAGE_TEXT "$(Welcome)"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\SquirrelPDF.exe"
!define MUI_FINISHPAGE_RUN_TEXT "$(Launch)"
!define MUI_FINISHPAGE_SHOWREADME
!define MUI_FINISHPAGE_SHOWREADME_TEXT "$(SetDefault)"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION DefaultPDF
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!define MUI_FINISHPAGE_TEXT "$(Complete)"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Farsi"
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "Russian"
!insertmacro MUI_LANGUAGE "Hindi"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "Arabic"
LangString Welcome ${LANG_ENGLISH} "Install Squirrel PDF for your Windows account. Close existing Squirrel PDF windows first.$\r$\n$\r$\nThe reader uses Windows PDF services. Editor & OCR uses WebView2. The optional Studio includes a local browser option and document converters.$\r$\n$\r$\nLocation: $INSTDIR"
LangString Welcome ${LANG_FARSI} "Squirrel PDF برای حساب فعلی نصب می‌شود. ابتدا پنجره‌های Squirrel PDF را ببندید. ویرایشگر از WebView2 استفاده می‌کند. بستهٔ استودیو شامل تبدیل اسناد و امکان اجرای ویرایشگر در مرورگر است.$\r$\n$\r$\n$INSTDIR"
LangString Launch ${LANG_ENGLISH} "Launch Squirrel PDF"
LangString Launch ${LANG_FARSI} "اجرای Squirrel PDF"
LangString SetDefault ${LANG_ENGLISH} "Choose Squirrel PDF as my default PDF reader in Windows Settings"
LangString SetDefault ${LANG_FARSI} "انتخاب Squirrel PDF به عنوان برنامهٔ پیش‌فرض PDF در تنظیمات ویندوز"
LangString Complete ${LANG_ENGLISH} "Squirrel PDF is installed. Would you like it to open PDF files by default?$\r$\n$\r$\nCheck the option below and click Finish. In Settings, choose .pdf and confirm Squirrel PDF."
LangString Complete ${LANG_FARSI} "نصب Squirrel PDF انجام شد. آیا می‌خواهید برنامهٔ پیش‌فرض PDF باشد؟ گزینهٔ زیر را فعال کنید و پایان را بزنید. سپس در تنظیمات ویندوز، Squirrel PDF را برای پسوند pdf انتخاب کنید."
LangString Desktop ${LANG_ENGLISH} "Desktop shortcut"
LangString Desktop ${LANG_FARSI} "میان‌بر دسکتاپ"
LangString Extras ${LANG_ENGLISH} "Studio • advanced tools and browser editor"
LangString Extras ${LANG_FARSI} "استودیو • ابزارهای پیشرفته و ویرایشگر مرورگر"
LangString Busy ${LANG_ENGLISH} "Close Squirrel PDF and its editor tabs. If you used Browser editor, wait three minutes and retry."
LangString Busy ${LANG_FARSI} "Squirrel PDF و تب‌های ویرایشگر را ببندید. اگر از ویرایشگر مرورگر استفاده کرده‌اید، سه دقیقه صبر کنید و دوباره تلاش کنید."
LangString DefaultHint ${LANG_ENGLISH} "Open Settings > Apps > Default apps and choose Squirrel PDF for .pdf."
LangString DefaultHint ${LANG_FARSI} "در تنظیمات ویندوز به بخش برنامه‌های پیش‌فرض بروید و برای PDF Squirrel PDF را انتخاب کنید."
LangString Welcome ${LANG_SIMPCHINESE} "安装前请关闭 Squirrel PDF。编辑器需要 WebView2。Studio 为可选组件。$\r$\n$\r$\n$INSTDIR"
LangString Welcome ${LANG_RUSSIAN} "Закройте Squirrel PDF перед установкой. Для редактора нужен WebView2. Пакет Studio можно установить по желанию.$\r$\n$\r$\n$INSTDIR"
LangString Welcome ${LANG_HINDI} "पहले Squirrel PDF बंद करें। संपादक के लिए WebView2 आवश्यक है। Studio वैकल्पिक है।$\r$\n$\r$\n$INSTDIR"
LangString Welcome ${LANG_GERMAN} "Schließen Sie Squirrel PDF vor der Installation. Der Editor benötigt WebView2. Studio ist optional.$\r$\n$\r$\n$INSTDIR"
LangString Welcome ${LANG_FRENCH} "Fermez Squirrel PDF avant l’installation. L’éditeur utilise WebView2. Studio est facultatif.$\r$\n$\r$\n$INSTDIR"
LangString Welcome ${LANG_SPANISH} "Cierra Squirrel PDF antes de instalar. El editor necesita WebView2. Studio es opcional.$\r$\n$\r$\n$INSTDIR"
LangString Welcome ${LANG_ARABIC} "أغلق Squirrel PDF قبل التثبيت. يتطلب المحرر WebView2. حزمة Studio اختيارية.$\r$\n$\r$\n$INSTDIR"
LangString Launch ${LANG_SIMPCHINESE} "启动 Squirrel PDF"
LangString Launch ${LANG_RUSSIAN} "Запустить Squirrel PDF"
LangString Launch ${LANG_HINDI} "Squirrel PDF शुरू करें"
LangString Launch ${LANG_GERMAN} "Squirrel PDF starten"
LangString Launch ${LANG_FRENCH} "Lancer Squirrel PDF"
LangString Launch ${LANG_SPANISH} "Iniciar Squirrel PDF"
LangString Launch ${LANG_ARABIC} "تشغيل Squirrel PDF"
LangString SetDefault ${LANG_SIMPCHINESE} "在 Windows 设置中将 Squirrel PDF 设为默认 PDF 阅读器"
LangString SetDefault ${LANG_RUSSIAN} "Выбрать Squirrel PDF по умолчанию в параметрах Windows"
LangString SetDefault ${LANG_HINDI} "Windows सेटिंग में Squirrel PDF को डिफ़ॉल्ट रीडर चुनें"
LangString SetDefault ${LANG_GERMAN} "Squirrel PDF in Windows als Standard auswählen"
LangString SetDefault ${LANG_FRENCH} "Choisir Squirrel PDF par défaut dans les paramètres Windows"
LangString SetDefault ${LANG_SPANISH} "Elegir Squirrel PDF como lector predeterminado en Windows"
LangString SetDefault ${LANG_ARABIC} "اختيار Squirrel PDF قارئًا افتراضيًا في إعدادات Windows"
LangString Complete ${LANG_SIMPCHINESE} "已安装 Squirrel PDF。若要设为默认程序，请勾选下方选项，完成后在 Windows 设置中确认。"
LangString Complete ${LANG_RUSSIAN} "Squirrel PDF установлен. Для выбора по умолчанию отметьте пункт ниже и подтвердите выбор для .pdf в параметрах Windows."
LangString Complete ${LANG_HINDI} "Squirrel PDF इंस्टॉल हो गया है। डिफ़ॉल्ट बनाने के लिए नीचे का विकल्प चुनें और Windows सेटिंग में .pdf के लिए पुष्टि करें।"
LangString Complete ${LANG_GERMAN} "Squirrel PDF ist installiert. Für die Standardzuordnung die Option unten aktivieren und Squirrel PDF für .pdf in Windows bestätigen."
LangString Complete ${LANG_FRENCH} "Squirrel PDF est installé. Pour en faire le lecteur par défaut, cochez la case puis confirmez votre choix pour .pdf dans Windows."
LangString Complete ${LANG_SPANISH} "Squirrel PDF está instalado. Para usarlo por defecto, marca la casilla y confirma la selección para .pdf en Windows."
LangString Complete ${LANG_ARABIC} "تم تثبيت Squirrel PDF. لجعله القارئ الافتراضي اختر الخيار أدناه وأكد اختيارك لملفات PDF في إعدادات Windows."
LangString Desktop ${LANG_SIMPCHINESE} "桌面快捷方式"
LangString Desktop ${LANG_RUSSIAN} "Ярлык на рабочем столе"
LangString Desktop ${LANG_HINDI} "डेस्कटॉप शॉर्टकट"
LangString Desktop ${LANG_GERMAN} "Desktopverknüpfung"
LangString Desktop ${LANG_FRENCH} "Raccourci sur le bureau"
LangString Desktop ${LANG_SPANISH} "Acceso directo en el escritorio"
LangString Desktop ${LANG_ARABIC} "اختصار سطح المكتب"
LangString Extras ${LANG_SIMPCHINESE} "Studio • 高级工具和浏览器编辑器"
LangString Extras ${LANG_RUSSIAN} "Studio • дополнительные инструменты и веб-редактор"
LangString Extras ${LANG_HINDI} "Studio • उन्नत टूल और ब्राउज़र संपादक"
LangString Extras ${LANG_GERMAN} "Studio • Erweiterte Tools und Browser-Editor"
LangString Extras ${LANG_FRENCH} "Studio • Outils avancés et éditeur web"
LangString Extras ${LANG_SPANISH} "Studio • Herramientas avanzadas y editor web"
LangString Extras ${LANG_ARABIC} "Studio • أدوات متقدمة ومحرر المتصفح"
LangString Busy ${LANG_SIMPCHINESE} "请关闭 Squirrel PDF 和编辑器标签页。使用浏览器后请等待三分钟再重试。"
LangString Busy ${LANG_RUSSIAN} "Закройте Squirrel PDF и вкладки редактора. После работы в браузере подождите три минуты и повторите попытку."
LangString Busy ${LANG_HINDI} "Squirrel PDF और संपादक के टैब बंद करें। ब्राउज़र का उपयोग किया हो तो तीन मिनट बाद पुनः प्रयास करें।"
LangString Busy ${LANG_GERMAN} "Squirrel PDF und Editor-Tabs schließen. Nach Verwendung des Browser-Editors drei Minuten warten und erneut versuchen."
LangString Busy ${LANG_FRENCH} "Fermez Squirrel PDF et les onglets de l’éditeur. Après avoir utilisé le navigateur, attendez trois minutes puis réessayez."
LangString Busy ${LANG_SPANISH} "Cierra Squirrel PDF y sus pestañas. Si usaste el navegador, espera tres minutos y vuelve a intentarlo."
LangString Busy ${LANG_ARABIC} "أغلق Squirrel PDF وتبويبات المحرر. إذا استخدمت المتصفح فانتظر ثلاث دقائق ثم أعد المحاولة."
LangString DefaultHint ${LANG_SIMPCHINESE} "请在 Windows 默认应用设置中为 .pdf 选择 Squirrel PDF。"
LangString DefaultHint ${LANG_RUSSIAN} "Выберите Squirrel PDF для .pdf в приложениях по умолчанию."
LangString DefaultHint ${LANG_HINDI} "डिफ़ॉल्ट ऐप सेटिंग में .pdf के लिए Squirrel PDF चुनें।"
LangString DefaultHint ${LANG_GERMAN} "Unter Standard-Apps für .pdf Squirrel PDF wählen."
LangString DefaultHint ${LANG_FRENCH} "Choisissez Squirrel PDF pour .pdf dans les applications par défaut."
LangString DefaultHint ${LANG_SPANISH} "Elige Squirrel PDF para .pdf en las aplicaciones predeterminadas."
LangString DefaultHint ${LANG_ARABIC} "اختر Squirrel PDF لملفات PDF من التطبيقات الافتراضية."
Function .onInit
  ${IfNot} ${RunningX64}
  ${OrIfNot} ${AtLeastWin10}
    MessageBox MB_ICONSTOP "Squirrel PDF requires Windows 10 or 11 x64."
    Abort
  ${EndIf}
  SetRegView 64
  SetShellVarContext current
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\Squirrel PDF"
  !insertmacro MUI_LANGDLL_DISPLAY
  Call RestoreComponentChoices
FunctionEnd
Function un.onInit
  SetRegView 64
  SetShellVarContext current
  !insertmacro MUI_UNGETLANGUAGE
FunctionEnd
Function DefaultPDF
  ClearErrors
  ReadRegStr $0 HKLM "SOFTWARE\Microsoft\Windows NT\CurrentVersion" "CurrentBuildNumber"
  ClearErrors
  ${If} $0 >= 22621
    ExecShell "open" "ms-settings:defaultapps?registeredAppUser=Squirrel%20PDF"
  ${Else}
    ExecShell "open" "ms-settings:defaultapps"
  ${EndIf}
  IfErrors 0 +2
    MessageBox MB_OK "$(DefaultHint)"
FunctionEnd
!macro CheckRunning
  retry:
  IfFileExists "$INSTDIR\SquirrelPDF.exe" 0 checkstudio
  ClearErrors
  FileOpen $1 "$INSTDIR\SquirrelPDF.exe" a
  IfErrors blocked
  FileClose $1
  checkstudio:
  IfFileExists "$INSTDIR\Studio\python312.dll" 0 checkstudio313
  ClearErrors
  FileOpen $1 "$INSTDIR\Studio\python312.dll" a
  IfErrors blocked
  FileClose $1
  checkstudio313:
  IfFileExists "$INSTDIR\Studio\python313.dll" 0 done
  ClearErrors
  FileOpen $1 "$INSTDIR\Studio\python313.dll" a
  IfErrors blocked
  FileClose $1
  Goto done
  blocked:
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(Busy)" IDRETRY retry
  Abort
  done:
!macroend
Section "Squirrel PDF" Core
  SectionIn RO
  !insertmacro CheckRunning
  SetOutPath "$INSTDIR"
  SetOverwrite on
  File /oname=SquirrelPDF.exe "../target/x86_64-pc-windows-msvc/release/squirrel-pdf.exe"
  File "../README-FA.txt"
  File "../LICENSE"
  File "../Guide-FA.pdf"
  File "../THIRD-PARTY-NOTICES.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Squirrel PDF.lnk" "$INSTDIR\SquirrelPDF.exe"
  WriteRegStr HKCU "Software\Classes\${PROG}" "" "Squirrel PDF Document"
  WriteRegStr HKCU "Software\Classes\${PROG}\DefaultIcon" "" '$\"$INSTDIR\SquirrelPDF.exe$\",0'
  WriteRegStr HKCU "Software\Classes\${PROG}\shell\open\command" "" '$\"$INSTDIR\SquirrelPDF.exe$\" $\"%1$\"'
  WriteRegStr HKCU "Software\Classes\${PROG}\Application" "ApplicationName" "${APP}"
  WriteRegStr HKCU "Software\Classes\Applications\SquirrelPDF.exe" "FriendlyAppName" "${APP}"
  WriteRegStr HKCU "Software\Classes\Applications\SquirrelPDF.exe\SupportedTypes" ".pdf" ""
  WriteRegStr HKCU "Software\Classes\Applications\SquirrelPDF.exe\shell\open\command" "" '$\"$INSTDIR\SquirrelPDF.exe$\" $\"%1$\"'
  WriteRegStr HKCU "Software\Classes\.pdf\OpenWithProgids" "${PROG}" ""
  WriteRegStr HKCU "${CAP}" "ApplicationDescription" "Read, annotate, organize and convert PDF documents."
  WriteRegStr HKCU "${CAP}" "ApplicationName" "${APP}"
  WriteRegStr HKCU "${CAP}" "ApplicationIcon" '$\"$INSTDIR\SquirrelPDF.exe$\",0'
  WriteRegStr HKCU "${CAP}\FileAssociations" ".pdf" "${PROG}"
  WriteRegStr HKCU "${CAP}\MimeAssociations" "application/pdf" "${PROG}"
  WriteRegStr HKCU "Software\RegisteredApplications" "${APP}" "${CAP}"
  WriteRegStr HKCU "${ARP}" "Publisher" "Squirrel-Ware"
  WriteRegStr HKCU "${ARP}" "URLInfoAbout" "https://github.com/Squirrel-Ware/squirrel-pdf"
  WriteRegStr HKCU "${ARP}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${ARP}" "DisplayVersion" "0.8.1"
  WriteRegStr HKCU "${ARP}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${ARP}" "DisplayIcon" "$INSTDIR\SquirrelPDF.exe,0"
  WriteRegStr HKCU "${ARP}" "UninstallString" '$\"$INSTDIR\Uninstall.exe$\"'
  WriteRegDWORD HKCU "${ARP}" "NoModify" 1
  WriteRegDWORD HKCU "${ARP}" "NoRepair" 1
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd
!macro LegacyRuntimeCleanup
  ClearErrors
  Delete "$INSTDIR\Studio\packages\pikepdf.libs\msvcp140-7c26614e1d733892c2deac7e245ce115.dll"
  IfFileExists "$INSTDIR\Studio\packages\pikepdf.libs\msvcp140-7c26614e1d733892c2deac7e245ce115.dll" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\pikepdf.libs\msvcp140-7c26614e1d733892c2deac7e245ce115.dll"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\pikepdf.libs\qpdf30-14efc7eef6c9cae2095b94960308fa11.dll"
  IfFileExists "$INSTDIR\Studio\packages\pikepdf.libs\qpdf30-14efc7eef6c9cae2095b94960308fa11.dll" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\pikepdf.libs\qpdf30-14efc7eef6c9cae2095b94960308fa11.dll"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\_msi.pyd"
  IfFileExists "$INSTDIR\Studio\_msi.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\_msi.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\PIL\_avif.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\PIL\_avif.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\PIL\_avif.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\PIL\_imaging.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\PIL\_imaging.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\PIL\_imaging.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\PIL\_imagingcms.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\PIL\_imagingcms.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\PIL\_imagingcms.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\PIL\_imagingft.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\PIL\_imagingft.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\PIL\_imagingft.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\PIL\_imagingmath.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\PIL\_imagingmath.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\PIL\_imagingmath.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\PIL\_imagingmorph.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\PIL\_imagingmorph.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\PIL\_imagingmorph.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\PIL\_imagingtk.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\PIL\_imagingtk.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\PIL\_imagingtk.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\PIL\_webp.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\PIL\_webp.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\PIL\_webp.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\_cffi_backend.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\_cffi_backend.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\_cffi_backend.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\bidi\bidi.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\bidi\bidi.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\bidi\bidi.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\charset_normalizer\cd.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\charset_normalizer\cd.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\charset_normalizer\cd.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\charset_normalizer\md.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\charset_normalizer\md.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\charset_normalizer\md.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\lxml\_elementpath.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\lxml\_elementpath.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\lxml\_elementpath.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\lxml\builder.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\lxml\builder.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\lxml\builder.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\lxml\etree.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\lxml\etree.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\lxml\etree.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\lxml\html\_difflib.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\lxml\html\_difflib.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\lxml\html\_difflib.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\lxml\html\diff.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\lxml\html\diff.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\lxml\html\diff.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\lxml\objectify.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\lxml\objectify.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\lxml\objectify.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\lxml\sax.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\lxml\sax.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\lxml\sax.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\pikepdf\_core.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\pikepdf\_core.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\pikepdf\_core.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\packages\yaml\_yaml.cp312-win_amd64.pyd"
  IfFileExists "$INSTDIR\Studio\packages\yaml\_yaml.cp312-win_amd64.pyd" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\packages\yaml\_yaml.cp312-win_amd64.pyd"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\python312._pth"
  IfFileExists "$INSTDIR\Studio\python312._pth" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\python312._pth"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\python312.dll"
  IfFileExists "$INSTDIR\Studio\python312.dll" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\python312.dll"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
  ClearErrors
  Delete "$INSTDIR\Studio\python312.zip"
  IfFileExists "$INSTDIR\Studio\python312.zip" 0 +5
  DetailPrint "Cleanup failed: $INSTDIR\Studio\python312.zip"
  MessageBox MB_ICONSTOP|MB_OK "Unable to remove an obsolete Studio runtime file." /SD IDOK
  SetErrorLevel 1
  Abort
!macroend
Section "$(Extras)" Studio
  !insertmacro LegacyRuntimeCleanup
  SetOutPath "$INSTDIR\Studio"
  WriteRegDWORD HKCU "${ARP}" "Studio" 1
  File /r "../../runtime/*"
  File "../studio/*.py"
  File "../studio/*.ttf"
  File "../studio/FONT-NOTICES.txt"
  SetOutPath "$INSTDIR\Studio\web"
  File /r "../ui/*"
  SetOutPath "$INSTDIR"
  CreateShortcut "$SMPROGRAMS\Squirrel PDF Browser Editor.lnk" "$INSTDIR\SquirrelPDF.exe" "--browser"
SectionEnd
Section "$(Desktop)" Desk
  WriteRegDWORD HKCU "${ARP}" "DesktopShortcut" 1
  CreateShortcut "$DESKTOP\Squirrel PDF.lnk" "$INSTDIR\SquirrelPDF.exe"
SectionEnd
Section "-SaveComponentChoices"
  SectionGetFlags ${Studio} $0
  IntOp $0 $0 & ${SF_SELECTED}
  ${If} $0 == 0
    WriteRegDWORD HKCU "${ARP}" "Studio" 0
  ${Else}
    WriteRegDWORD HKCU "${ARP}" "Studio" 1
  ${EndIf}

  SectionGetFlags ${Desk} $0
  IntOp $0 $0 & ${SF_SELECTED}
  ${If} $0 == 0
    Delete "$DESKTOP\Squirrel PDF.lnk"
    WriteRegDWORD HKCU "${ARP}" "DesktopShortcut" 0
  ${Else}
    WriteRegDWORD HKCU "${ARP}" "DesktopShortcut" 1
  ${EndIf}
SectionEnd

Function RestoreComponentChoices
  ClearErrors
  ReadRegStr $0 HKCU "${ARP}" "InstallLocation"

  ${If} $0 == $INSTDIR
    ClearErrors
    ReadRegDWORD $1 HKCU "${ARP}" "Studio"

    ${If} ${Errors}
      StrCpy $1 0
    ${EndIf}

    ${If} $1 == 1
      !insertmacro SelectSection ${Studio}
      SectionGetFlags ${Studio} $2
      IntOp $2 $2 | ${SF_RO}
      SectionSetFlags ${Studio} $2
    ${Else}
      !insertmacro UnselectSection ${Studio}
    ${EndIf}

    IfFileExists "$DESKTOP\Squirrel PDF.lnk" desktop_present desktop_absent

    desktop_present:
      !insertmacro SelectSection ${Desk}
      Goto check_runtime

    desktop_absent:
      !insertmacro UnselectSection ${Desk}
  ${EndIf}

  check_runtime:
  IfFileExists "$INSTDIR\Studio\*.*" runtime_present choices_done

  runtime_present:
    !insertmacro SelectSection ${Studio}
    SectionGetFlags ${Studio} $2
    IntOp $2 $2 | ${SF_RO}
    SectionSetFlags ${Studio} $2

  choices_done:
FunctionEnd

Section "Uninstall"
  !insertmacro CheckRunning
  DeleteRegValue HKCU "Software\RegisteredApplications" "${APP}"
  DeleteRegValue HKCU "Software\Classes\.pdf\OpenWithProgids" "${PROG}"
  DeleteRegKey HKCU "Software\Classes\${PROG}"
  ReadRegStr $4 HKCU "Software\Classes\Applications\SquirrelPDF.exe\shell\open\command" ""
  ${If} $4 == '$\"$INSTDIR\SquirrelPDF.exe$\" $\"%1$\"'
    DeleteRegKey HKCU "Software\Classes\Applications\SquirrelPDF.exe"
  ${EndIf}
  DeleteRegKey HKCU "${CAP}"
  DeleteRegValue HKCU "Software\SquirrelPDF" "SetupLanguage"
  DeleteRegKey /ifempty HKCU "Software\SquirrelPDF"
  ReadRegDWORD $2 HKCU "${ARP}" "Studio"
  ReadRegDWORD $3 HKCU "${ARP}" "DesktopShortcut"
  DeleteRegKey HKCU "${ARP}"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
  ${If} $2 == 1
    Delete "$SMPROGRAMS\Squirrel PDF Browser Editor.lnk"
    !include "remove-generated.nsh"
  ${EndIf}
  Delete "$SMPROGRAMS\Squirrel PDF.lnk"
  ${If} $3 == 1
    Delete "$DESKTOP\Squirrel PDF.lnk"
  ${EndIf}
  Delete "$INSTDIR\SquirrelPDF.exe"
  Delete "$INSTDIR\Guide-FA.pdf"
  Delete "$INSTDIR\README-FA.txt"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\THIRD-PARTY-NOTICES.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
