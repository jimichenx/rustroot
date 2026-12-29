// ANCHOR: roundtrip_and_shrink
#[derive(Debug, PartialEq, Eq, Clone)]
struct Frame {
    tag: u8,
    payload: Vec<u8>,
}

fn encode(frame: &Frame) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + frame.payload.len());
    out.push(frame.tag);
    out.push(frame.payload.len() as u8);
    out.extend_from_slice(&frame.payload);
    out
}

fn decode(bytes: &[u8]) -> Result<Frame, &'static str> {
    let (&tag, rest) = bytes.split_first().ok_or("missing tag")?;
    let (&len, body) = rest.split_first().ok_or("missing length")?;
    let len = usize::from(len);
    if body.len() != len {
        return Err("payload length mismatch");
    }
    Ok(Frame {
        tag,
        payload: body.to_vec(),
    })
}

fn shrink_failing_input<F>(mut data: Vec<u8>, predicate: F) -> Vec<u8>
where
    F: Fn(&[u8]) -> bool,
{
    while data.len() > 1 {
        let mid = data.len() / 2;
        if !predicate(&data[..mid]) {
            data.truncate(mid);
        } else if !predicate(&data[mid..]) {
            data = data[mid..].to_vec();
        } else {
            break;
        }
    }
    data
}

fn main() {
    let sample = Frame {
        tag: 7,
        payload: vec![1, 2, 3],
    };
    assert_eq!(decode(&encode(&sample)), Ok(sample));

    for bad in [&[][..], &[1], &[1, 9, 2], &[2, 0, 99]] {
        let _ = decode(bad);
    }

    let raw = vec![1, 4, 2, 9, 255, 8, 3, 0];
    let minimal = shrink_failing_input(raw, |xs| xs.iter().all(|&b| b < 200));
    println!("roundtrip ok, minimal failing input = {minimal:?}");
}
// ANCHOR_END: roundtrip_and_shrink
