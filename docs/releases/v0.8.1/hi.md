# 🐿️ Squirrel PDF — 0.8.1 पूर्वावलोकन

**छोटा सॉफ्टवेयर, बड़ी संभावनाएँ।**

🌐 **भाषा चुनें:** [English](en.md) · [فارسی](fa.md) · [简体中文](zh.md) · [हिन्दी](hi.md) · [العربية](ar.md)

[![Download](https://img.shields.io/badge/Download-Windows_x64-0078D4?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/Squirrel-PDF-0.8.1-Setup-x64.exe)

![Rust](https://img.shields.io/badge/Powered_by-Rust-black?logo=rust)
![License](https://img.shields.io/badge/License-MIT-green)
![Version](https://img.shields.io/badge/Version-0.8.1-orange)

---

## 👋 Squirrel PDF में आपका स्वागत है

Squirrel PDF Windows के लिए एक हल्का, निःशुल्क और ओपन-सोर्स PDF रीडर तथा एडिटर है, जिसे **Squirrel-Ware** ने Rust का उपयोग करके विकसित किया है।

हमारा उद्देश्य PDF पढ़ने, संपादित करने, परिवर्तित करने और दस्तावेज़ों का प्रबंधन करने की सुविधाएँ एक ही एप्लिकेशन में उपलब्ध कराना है।

## ✨ मुख्य विशेषताएँ

| सुविधा | विवरण |
| --- | --- |
| 📖 PDF रीडर | PDF दस्तावेज़ पढ़ें और ब्राउज़ करें। |
| 📝 PDF संपादन | PDF दस्तावेज़ों में बदलाव करें। |
| 🛠️ दस्तावेज़ टूल | 39 दस्तावेज़ टूल उपलब्ध हैं। |
| 🔍 ऑफ़लाइन OCR | इंटरनेट के बिना अंग्रेज़ी और फ़ारसी टेक्स्ट पहचानें। |
| 🎨 Studio | वैकल्पिक उन्नत दस्तावेज़ टूल। |
| 🔄 फ़ाइल रूपांतरण | समर्थित दस्तावेज़ प्रारूपों में रूपांतरण। |
| 🌍 बहुभाषी | कई भाषाओं वाला यूज़र इंटरफ़ेस। |
| 💬 अनुवाद | अपने क्रेडेंशियल के साथ वैकल्पिक ऑनलाइन अनुवाद। |
| 🔓 ओपन सोर्स | मूल स्रोत कोड MIT लाइसेंस के अंतर्गत। |

## 📥 डाउनलोड

| फ़ाइल | विवरण |
| --- | --- |
| 💻 [Windows x64 इंस्टॉलर](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/Squirrel-PDF-0.8.1-Setup-x64.exe) | मुख्य इंस्टॉलर — 40.66 MiB |
| 🔐 [SHA256SUMS.txt](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/SHA256SUMS.txt) | फ़ाइल सत्यापन चेकसम |
| 📦 [Python-bidi स्रोत कोड पैकेज](https://github.com/Squirrel-Ware/squirrel-pdf/releases/download/v0.8.1/python-bidi-0.6.12-source-bundle.zip) | अतिरिक्त निर्भरता स्रोत कोड |

## 🚀 इंस्टॉलेशन

1. Windows x64 इंस्टॉलर डाउनलोड करें।
2. फ़ाइल का SHA-256 चेकसम सत्यापित करें।
3. इंस्टॉलर चलाएँ।
4. आवश्यकता के अनुसार वैकल्पिक Studio घटक चुनें।
5. Squirrel PDF शुरू करें।

⚠️ यह पूर्वावलोकन डिजिटल रूप से हस्ताक्षरित नहीं है। Windows अज्ञात प्रकाशक की चेतावनी दिखा सकता है। चलाने से पहले फ़ाइल सत्यापित करें।

## 🛡️ सुरक्षा और सुधार

- 🔧 QPDF को 12.4.2 से 12.4.3 में अपडेट किया गया।
- 🐍 Studio में Python 3.13.17 शामिल है।
- 📦 कस्टम pikepdf 10.18.4 Windows wheel।
- 🔐 कस्टम wheel का SHA-256 सत्यापन।
- 🧹 अपग्रेड के दौरान पुरानी DLL फ़ाइलों को हटाना।
- 🧪 स्वचालित इंस्टॉलेशन, अपग्रेड और अनइंस्टॉलेशन परीक्षण।
- 🔍 CodeQL स्थिर कोड विश्लेषण।
- 🤖 Dependabot निर्भरता निगरानी।
- ⚙️ स्वचालित Windows CI बिल्ड।

Windows CI और कार्यात्मक परीक्षण सफल रहे। ब्राउज़र संसाधनों की अनुमति सूची ठीक करने के बाद CodeQL में कोई खुली चेतावनी नहीं थी। रिलीज़ के समय Dependabot में भी कोई खुली चेतावनी नहीं थी; गैर-Windows निर्भरताओं से संबंधित दो चेतावनियाँ बंद की गई थीं।

कस्टम pikepdf wheel Squirrel-Ware द्वारा बनाया गया है और यह आधिकारिक अपस्ट्रीम wheel नहीं है। बाइट-दर-बाइट पुनरुत्पादन की पुष्टि नहीं हुई है।

ये परिणाम पूर्ण सुरक्षा की गारंटी नहीं देते। नेटिव निर्भरताओं की सुरक्षा और लाइसेंस समीक्षा अभी व्यापक नहीं है।

## ⚙️ बिल्ड जानकारी

| विवरण | मान |
| --- | --- |
| 🏷️ संस्करण | 0.8.1 Preview |
| 📅 रिलीज़ की तारीख | 15 दिसंबर 2026 |
| 💻 प्लेटफ़ॉर्म | Windows x64 |
| 🦀 प्रोग्रामिंग भाषा | Rust |
| 📦 इंस्टॉलर आकार | 40.66 MiB |
| 🔨 बिल्ड | GitHub Actions #76 |
| 🔗 स्रोत कमिट | `a60a3ab` |
| 🐍 Python | 3.13.17 |
| 📚 pikepdf | 10.18.4 — कस्टम wheel |
| 📄 QPDF | 12.4.3 |
| 🔏 डिजिटल हस्ताक्षर | अहस्ताक्षरित |
| 📜 मूल कोड लाइसेंस | MIT |

🔗 [बिल्ड #76 देखें](https://github.com/Squirrel-Ware/squirrel-pdf/actions/runs/49630359206)

## 🔐 फ़ाइल सत्यापन

**इंस्टॉलर SHA-256:**

`f926fee1a34a4494506ec9839c7122908811ee898278a84c3a2e3228e4eca458`

**अतिरिक्त स्रोत कोड पैकेज SHA-256:**

`90d107e96a193d2b659687103f1fa368757d7847d159e795752a5228c21c2504`

PowerShell का उपयोग करके इंस्टॉलर सत्यापित करें:

`Get-FileHash .\Squirrel-PDF-0.8.1-Setup-x64.exe -Algorithm SHA256`

## 📜 लाइसेंस और ओपन सोर्स

Squirrel PDF का मूल स्रोत कोड MIT लाइसेंस के अंतर्गत उपलब्ध है। तृतीय-पक्ष घटकों के अपने संबंधित लाइसेंस हैं।

- 📄 [MIT लाइसेंस](https://github.com/Squirrel-Ware/squirrel-pdf/blob/v0.8.1/LICENSE)
- 📚 [तृतीय-पक्ष लाइसेंस सूचनाएँ](https://github.com/Squirrel-Ware/squirrel-pdf/blob/v0.8.1/THIRD-PARTY-NOTICES.txt)
- 📦 [स्रोत कोड संग्रह](https://github.com/Squirrel-Ware/squirrel-pdf/tree/v0.8.1/third_party/sources)
- ⚖️ [लाइसेंस जानकारी](https://github.com/Squirrel-Ware/squirrel-pdf/blob/v0.8.1/third_party/README.md)
- 🔧 [कस्टम wheel की स्रोत जानकारी](https://github.com/Squirrel-Ware/squirrel-pdf/tree/v0.8.1/third_party/wheels)

Python-bidi के अतिरिक्त स्रोत पैकेज में अपस्ट्रीम स्रोत कोड, निश्चित संस्करण वाली Rust निर्भरताएँ और उनकी लाइसेंस फ़ाइलें शामिल हैं। वितरित अपस्ट्रीम wheel के साथ इसकी सटीक अनुरूपता की स्वतंत्र पुष्टि नहीं हुई है।

उपयोगकर्ता संबंधित लाइसेंस की शर्तों के अनुसार अलग से इंस्टॉल की गई लाइब्रेरी को संगत संशोधित संस्करणों से बदल सकते हैं।

## ⚠️ पूर्वावलोकन सूचना

यह एक प्रारंभिक पूर्वावलोकन संस्करण है। कुछ सुविधाओं में त्रुटियाँ हो सकती हैं। सुरक्षा और स्थिरता की पूर्ण गारंटी नहीं है। महत्वपूर्ण दस्तावेज़ों का बैकअप रखें।

## 💬 प्रतिक्रिया और योगदान

- 🐛 [समस्या रिपोर्ट करें](https://github.com/Squirrel-Ware/squirrel-pdf/issues)
- 💡 [नई सुविधा सुझाएँ](https://github.com/Squirrel-Ware/squirrel-pdf/issues)
- 🛡️ [सुरक्षा समस्या रिपोर्ट करें](https://github.com/Squirrel-Ware/squirrel-pdf/security)
- 💻 [स्रोत कोड देखें](https://github.com/Squirrel-Ware/squirrel-pdf)
- ⭐ यदि परियोजना उपयोगी लगे, तो GitHub पर Star दें!

---

## 🐿️ Squirrel-Ware

**छोटा सॉफ्टवेयर, बड़ी संभावनाएँ।**

Rust से निर्मित। सावधानी से विकसित।

[🏠 आधिकारिक पेज](https://github.com/Squirrel-Ware) · [📦 रिलीज़](https://github.com/Squirrel-Ware/squirrel-pdf/releases) · [↩️ रिलीज़ पेज पर वापस जाएँ](https://github.com/Squirrel-Ware/squirrel-pdf/releases/tag/v0.8.1)

© 2026 Squirrel-Ware
