// The page's parser's trees, as examples/tree.rs writes md-rs's.
import {parse} from '../../website-rs/public/js/md.mjs'
import {createInterface} from 'node:readline'
const walk = (n, out) => {
    out.push(`${n.type} ${n.from} ${n.to}`)
    for (const p of n.parts) {
        if (p.text) out.push(`t ${p.text[0]} ${p.text[1]}`)
        else if (p.mark) out.push(`m ${p.mark[0]} ${p.mark[1]}`)
        else walk(p, out)
    }
}
for await (const line of createInterface({input: process.stdin})) {
    const out = []
    walk(parse(JSON.parse(line)), out)
    console.log(out.join('|'))
}
