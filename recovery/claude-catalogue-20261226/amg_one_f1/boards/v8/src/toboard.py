# toboard.py <st8.json> <st8c.json>: the pictures, line layers and texts the Penpot plugin fetches, for the full layout and the compact one
import sys, json, os, subprocess, base64, shutil, cv2
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); B = H + '/../board'; man = []
for f, tag, size in ((sys.argv[1], '', [2880, 1120]), (sys.argv[2], 'c_', [2880, 1120])):
    c = json.load(open(f, encoding='utf-8')); c['common']['live'] = 'board'; c['out'] = f'{B}/{tag}mix'; c['size'] = size; os.makedirs(c['out'], exist_ok=True); p = f'{B}/{tag}st.json'; json.dump(c, open(p, 'w')); subprocess.run([sys.executable, '-I', H + '/mix8.py', p], check=True)
    for n in c['states']:
        o = f"{c['out']}/{n}"; a = cv2.imread(o + '.png'); cv2.imwrite(o + '_b.png', a, [cv2.IMWRITE_PNG_COMPRESSION, 9]); open(f'{B}/bg_{tag}{n}.b64', 'wb').write(base64.b64encode(open(o + '_b.png', 'rb').read())); shutil.copyfile(o + '_shapes.svg', f'{B}/shapes_{tag}{n}.svg'); shutil.copyfile(o + '_texts.json', f'{B}/texts_{tag}{n}.json'); man.append({'key': tag + n, 'w': 1200 if tag else 1440, 'h': 540 if tag else 560, 'px': [a.shape[1], a.shape[0]], 'kb': os.path.getsize(o + '_b.png') // 1024})
json.dump(man, open(B + '/manifest.json', 'w'), indent=0); print(json.dumps(man))
